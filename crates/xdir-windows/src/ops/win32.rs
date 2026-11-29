//! Operaciones de archivos en Windows con `IFileOperation`: la misma maquinaria del Explorador
//! (progreso, conflictos, confirmaciones, papelera).
//!
//! Un `IFileOperationProgressSink` anota qué se creó, movió o mandó a la papelera, y con eso se
//! arma la operación inversa para deshacer (Ctrl+Z).

use super::{Op, OpResult, Undo, WM_APP_OP_DONE};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    BHID_SFUIObject, CMINVOKECOMMANDINFO, FILEOPERATION_FLAGS, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOCONFIRMMKDIR, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING,
    FOF_RENAMEONCOLLISION, FOFX_RECYCLEONDELETE, FileOperation, IContextMenu, IFileOperation,
    IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem, SHCreateItemFromParsingName,
    SIGDN, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{CreatePopupMenu, DestroyMenu, PostMessageW};
use windows::core::{AsImpl, HRESULT, HSTRING, PCWSTR, Ref, Result, implement, s, w};

use crate::platform::{Handle, HandleExt};
use crate::fs::wide_path;
use xdir_core::in_use::{InUseFailure, InUseItem};
use xdir_core::names;
use xdir_core::sys::{CopyPrims, ErrKind};

use super::WinCopyPrims;



pub fn spawn(owner: Handle, tx: Sender<OpResult>, op: Op) {
    let hwnd = owner.hwnd();
    let hwnd_raw = hwnd.0 as usize;
    std::thread::spawn(move || {
        let hwnd = HWND(hwnd_raw as *mut _);
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };
        let result = run(hwnd, op.clone()).unwrap_or_else(|e| {
            let (error, error_detail, in_use) = op_error(&op, &e);
            OpResult { error: Some(error), error_detail, in_use, ..Default::default() }
        });
        if tx.send(result).is_ok() {
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_APP_OP_DONE, WPARAM(0), LPARAM(0));
            }
        }
        if com {
            unsafe { CoUninitialize() };
        }
    });
}

/// El aviso de una operación que falló: qué no se pudo hacer, con qué elemento, por qué y qué
/// hacer. Si fue el acceso controlado a carpetas (issue #72: «Carpeta nueva» en Documentos
/// redirigido daba «no se encuentra»), lo dice y cómo permitir xdir. Con la explicación entera
/// para el cartel, si el aviso la acorta. Si lo tiene abierto otro programa (`InUse`), además
/// quién (el Restart Manager se consulta recién ahora que el fallo es definitivo, y desde el hilo
/// de la operación, no el de la ventana).
fn op_error(op: &Op, e: &windows::core::Error) -> (String, Option<String>, Option<InUseFailure>) {
    let path = match op {
        // Lo que se crea va en `parent`: el acceso controlado mira esa carpeta.
        Op::NewFolder { parent } | Op::NewFile { parent } => parent.clone(),
        Op::Rename { path, .. } => path.clone(),
        Op::Delete { paths, .. } => paths.first().cloned().unwrap_or_default(),
        Op::Shortcuts { targets } => targets.first().cloned().unwrap_or_default(),
        Op::Undo(_) => return (format!("No se pudo deshacer: {}.", xdir_core::sys::lower_first(&super::errors::win_message(e))), None, None),
    };
    let present = || super::errors::exists(&path);
    let failed = super::errors::write_error(e.code().0 as u32, &e.message(), &path, &present);
    let (notice, detail) = super::errors::op_message(op, &failed, failed.kind == ErrKind::NotFound && present());
    let in_use = (failed.kind == ErrKind::InUse)
        .then(|| WinCopyPrims.holders(&failed.path))
        .filter(|holders| !holders.is_empty())
        .map(|holders| InUseFailure { op: op.clone(), items: vec![InUseItem { path: failed.path.clone(), holders }] });
    (notice, detail, in_use)
}

fn run(hwnd: HWND, op: Op) -> Result<OpResult> {
    // Los deshacer de varios pasos usan una operación del Shell por paso.
    if let Op::Undo(undo) = &op {
        return undo_any(hwnd, undo);
    }
    if let Op::Shortcuts { targets } = &op {
        return create_shortcuts(targets);
    }
    let fo: IFileOperation = unsafe { CoCreateInstance(&FileOperation, None, CLSCTX_ALL)? };
    let recorder: IFileOperationProgressSink = Recorder::default().into();
    unsafe {
        fo.SetOwnerWindow(hwnd)?;
        fo.Advise(&recorder)?;
    }
    let mut flags = FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR;
    let mut rename_after = false;
    let mut focus = None;
    // Carpeta que creó «Carpeta nueva con la selección» (se quita si no se movió nada).
    // Error de `PerformOperations` cuando igual hay algo hecho que deshacer.

    match &op {
        Op::Delete { paths, recycle } => {
            flags = if *recycle { FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE } else { FILEOPERATION_FLAGS(0) };
            for p in paths {
                unsafe { fo.DeleteItem(&item(p)?, None)? };
            }
        }
        Op::Rename { path, new_name } => {
            unsafe { fo.RenameItem(&item(path)?, &HSTRING::from(new_name.as_str()), None)? };
            focus = path.parent().map(|p| p.join(new_name));
        }
        Op::NewFolder { parent } => {
            // Sin `FOF_NOERRORUI` el Shell muestra su propio cartel si falla (issue #72: con el
            // acceso controlado a carpetas, «no se encontró el elemento») y la da por cancelada.
            flags |= FOF_RENAMEONCOLLISION | FOF_NOERRORUI;
            rename_after = true;
            unsafe {
                fo.NewItem(&item(parent)?, FILE_ATTRIBUTE_DIRECTORY.0, w!("Nueva carpeta"), PCWSTR::null(), None)?;
            }
        }
        Op::NewFile { parent } => {
            // Con FOF_RENAMEONCOLLISION el Shell lo llama «Nuevo documento de texto (2).txt» si ya existe.
            flags |= FOF_RENAMEONCOLLISION | FOF_NOERRORUI;
            rename_after = true;
            unsafe {
                fo.NewItem(&item(parent)?, FILE_ATTRIBUTE_NORMAL.0, w!("Nuevo documento de texto.txt"), PCWSTR::null(), None)?;
            }
        }
        Op::Undo(undo) => return undo_any(hwnd, undo),
        Op::Shortcuts { .. } => return Ok(OpResult::default()),
    }

    unsafe {
        fo.SetOperationFlags(flags)?;
        // Si el usuario cancela, PerformOperations devuelve error: no es una falla real.
        let performed = fo.PerformOperations();
        let aborted = fo.GetAnyOperationsAborted().map(|b| b.as_bool()).unwrap_or(false);
        if let Err(e) = performed
            && !aborted
        {
            return Err(e);
        }
        // Con `FOF_NOERRORUI` un elemento que falla no muestra nada y solo deja «abortado»; el
        // motivo llega en `Post*Item` (lo anota el `Recorder`). Sin uno, el usuario canceló.
        if aborted
            && flags.0 & FOF_NOERRORUI.0 != 0
            && let Some(hr) = recorder_failure(&recorder).filter(|hr| !is_cancel(*hr))
        {
            return Err(windows::core::Error::from_hresult(hr));
        }
    }

    let log = recorder_log(&recorder);
    let select = Vec::new();
    let undo = match op {
        Op::Delete { recycle: true, .. } => Some(Undo::Recycled(
            log.iter().filter_map(|r| Some((r.created.clone()?, r.source.clone()?))).collect(),
        )),
        Op::Delete { recycle: false, .. } => None,
        Op::Rename { path, .. } => {
            let new = log.iter().find_map(|r| r.created.clone()).map(PathBuf::from);
            let old_name = path.file_name().map(|n| n.to_string_lossy().into_owned());
            focus = new.clone().or(focus);
            match (new, old_name) {
                (Some(new), Some(old_name)) => Some(Undo::Rename { path: new, old_name }),
                _ => None,
            }
        }
        Op::NewFolder { .. } | Op::NewFile { .. } => {
            let created: Vec<PathBuf> = log.iter().filter_map(|r| r.created.clone()).map(PathBuf::from).collect();
            focus = created.first().cloned();
            Some(Undo::Created(created))
        }
        Op::Undo(_) | Op::Shortcuts { .. } => None,
    };
    // Nada que deshacer si no pasó nada (todo cancelado u omitido).
    let undo = undo.filter(|u| match u {
        Undo::Created(v) => !v.is_empty(),
        Undo::Moved(v) => !v.is_empty(),
        Undo::Recycled(v) => !v.is_empty(),
        Undo::Rename { .. } | Undo::Batch(_) | Undo::CreatedFolder(_) => true,
        Undo::CreatedIds(v) => !v.is_empty(),
        Undo::Renames(v) => !v.is_empty(),
    });
    Ok(OpResult { undo, focus, rename_after, error: None, error_detail: None, select, in_use: None })
}

/// «Crear acceso directo»: un `.lnk` junto a cada uno («nombre - Acceso directo.lnk», « (2)»…).
fn create_shortcuts(targets: &[PathBuf]) -> Result<OpResult> {
    let (mut created, mut errors) = (Vec::new(), Vec::new());
    for target in targets {
        let (Some(parent), Some(name)) = (target.parent(), target.file_name()) else { continue };
        let name = name.to_string_lossy();
        let lnk = names::free_name(parent, &|n| names::shortcut_name(&name, names::LinkStyle::Lnk, n), &|p| std::fs::symlink_metadata(p).is_ok());
        match crate::shell::win32::create_lnk(target, &lnk) {
            Ok(()) => created.push(lnk),
            Err(e) => {
                let failed = super::errors::write_error(e.code().0 as u32, &e.message(), parent, &|| super::errors::exists(parent));
                errors.push(failed.notice(&format!("crear el acceso directo a «{name}»")));
            }
        }
    }
    let rename_after = created.len() == 1;
    Ok(OpResult {
        undo: (!created.is_empty()).then(|| Undo::Created(created.clone())),
        focus: created.last().cloned(),
        rename_after,
        error: (!errors.is_empty()).then(|| errors.join("; ")),
        error_detail: None,
        select: created,
        in_use: None,
    })
}

/// Deshace `undo`: los pasos de un `Batch` en orden inverso (juntando los errores) y una carpeta
/// creada solo si quedó vacía; lo demás con `run_undo`.
fn undo_any(hwnd: HWND, undo: &Undo) -> Result<OpResult> {
    match undo {
        Undo::Batch(steps) => {
            let mut errors = Vec::new();
            for step in steps.iter().rev() {
                match undo_any(hwnd, step) {
                    Ok(r) => errors.extend(r.error),
                    Err(e) => errors.push(format!("No se pudo deshacer: {}.", xdir_core::sys::lower_first(&super::errors::win_message(&e)))),
                }
            }
            Ok(OpResult { error: (!errors.is_empty()).then(|| errors.join("; ")), ..Default::default() })
        }
        Undo::CreatedFolder(folder) => {
            let empty = std::fs::read_dir(folder).is_ok_and(|mut it| it.next().is_none());
            if empty {
                unsafe {
                    let fo: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
                    fo.SetOwnerWindow(hwnd)?;
                    fo.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE)?;
                    fo.DeleteItem(&item(folder)?, None)?;
                    fo.PerformOperations()?;
                }
            }
            Ok(OpResult::default())
        }
        other => {
            let fo: IFileOperation = unsafe { CoCreateInstance(&FileOperation, None, CLSCTX_ALL)? };
            unsafe { fo.SetOwnerWindow(hwnd)? };
            run_undo(&fo, other)
        }
    }
}

fn run_undo(fo: &IFileOperation, undo: &Undo) -> Result<OpResult> {
    let mut focus = None;
    unsafe {
        fo.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR)?;
        match undo {
            // Renombrar varios se deshace en el núcleo (`rename_many::rename_all`): nunca llega acá.
            Undo::Renames(_) => return Err(windows::core::Error::new(windows::Win32::Foundation::E_NOTIMPL, "Renombrar varios se deshace en el núcleo")),
            Undo::Rename { path, old_name } => {
                fo.RenameItem(&item(path)?, &HSTRING::from(old_name.as_str()), None)?;
                focus = path.parent().map(|p| p.join(old_name));
            }
            Undo::Created(paths) => {
                fo.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE)?;
                for p in paths.iter().filter(|p| p.exists()) {
                    fo.DeleteItem(&item(p)?, None)?;
                }
            }
            Undo::Moved(pairs) => {
                for (now, before) in pairs {
                    let (Some(parent), Some(name)) = (before.parent(), before.file_name()) else { continue };
                    fo.MoveItem(&item(now)?, &item(parent)?, &HSTRING::from(name), None)?;
                }
            }
            Undo::Recycled(items) => {
                // "Restaurar" de la papelera devuelve cada elemento a su lugar original, si está
                // libre: lo que apareció después con ese nombre no se pisa.
                let mut taken = Vec::new();
                for (recycled, original) in items {
                    if let Some(busy) = super::prims::first_taken(&[original.as_path()], &|p| p.exists()) {
                        taken.push(format!("No se devolvió «{}»: ya hay otro elemento con ese nombre ahí, no se pisa.", xdir_core::sys::shown_name(busy)));
                        continue;
                    }
                    if restore_from_recycle_bin(recycled).is_err() {
                        let (Some(parent), Some(name)) = (original.parent(), original.file_name()) else { continue };
                        let it: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(recycled.as_str()), None)?;
                        fo.MoveItem(&it, &item(parent)?, &HSTRING::from(name), None)?;
                    }
                    focus = Some(original.clone());
                }
                fo.PerformOperations().ok();
                let error = (!taken.is_empty()).then(|| taken.join("; "));
                return Ok(OpResult { focus, error, ..Default::default() });
            }
            // Los resuelve `undo_any` antes de llegar acá.
            Undo::Batch(_) | Undo::CreatedFolder(_) => return Ok(OpResult::default()),
            // Lo arma y lo deshace el motor de copia (compara la identidad antes de tocar).
            Undo::CreatedIds(_) => return Ok(OpResult { error: Some("lo deshace el motor de copia".into()), ..Default::default() }),
        }
        fo.PerformOperations()?;
    }
    Ok(OpResult { focus, ..Default::default() })
}

/// `CMIC_MASK_NOASYNC`: `InvokeCommand` no vuelve hasta que el verbo terminó (el motor de copia
/// renombra lo restaurado enseguida). Sin `CMIC_MASK_FLAG_NO_UI`: si el lugar está ocupado, el
/// sistema pregunta (Reemplazar / Omitir) en vez de decidir solo.
const CMIC_MASK_NOASYNC: u32 = 0x0000_0100;

pub(super) fn restore_from_recycle_bin(parsing_name: &str) -> Result<()> {
    unsafe {
        let it: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(parsing_name), None)?;
        let menu: IContextMenu = it.BindToHandler(None, &BHID_SFUIObject)?;
        // Algunos handlers solo aceptan verbos después de armar el menú.
        let hmenu = CreatePopupMenu()?;
        let _ = menu.QueryContextMenu(hmenu, 0, 1, 0x7FFF, 0);
        let info = CMINVOKECOMMANDINFO {
            cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32,
            fMask: CMIC_MASK_NOASYNC,
            lpVerb: s!("undelete"),
            nShow: 1,
            ..Default::default()
        };
        let result = menu.InvokeCommand(&info);
        let _ = DestroyMenu(hmenu);
        result
    }
}

/// Manda un elemento a la Papelera (para el motor de copia: lo reemplazado). Devuelve su nombre de
/// análisis dentro de la Papelera (lo que usa `restore_from_recycle_bin`), o `None` si no quedó
/// ahí: borrado definitivamente (no entraba) o no se hizo nada. `FOF_WANTNUKEWARNING` hace que el
/// sistema pregunte antes de borrar algo que no entra en la Papelera. COM tiene que estar iniciado
/// en el hilo.
pub(super) fn recycle_one(path: &Path) -> Result<Option<String>> {
    let fo: IFileOperation = unsafe { CoCreateInstance(&FileOperation, None, CLSCTX_ALL)? };
    let recorder: IFileOperationProgressSink = Recorder::default().into();
    unsafe {
        fo.Advise(&recorder)?;
        fo.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_SILENT | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_WANTNUKEWARNING)?;
        fo.DeleteItem(&item(path)?, None)?;
        fo.PerformOperations()?;
        if fo.GetAnyOperationsAborted().map(|b| b.as_bool()).unwrap_or(false) {
            // Con `FOF_NOERRORUI` el Shell no muestra nada cuando un elemento falla (en uso, sin
            // permiso…) y solo da «abortado»; el motivo verdadero llega en `PostDeleteItem`. Si hubo
            // uno, ese es el error; si no, el usuario contestó que no al aviso (`E_ABORT`).
            let hr = recorder_failure(&recorder).filter(|hr| !is_cancel(*hr)).unwrap_or(windows::Win32::Foundation::E_ABORT);
            return Err(windows::core::Error::from_hresult(hr));
        }
    }
    Ok(recorder_log(&recorder).into_iter().find_map(|r| r.created))
}

/// ¿El `HRESULT` es una cancelación (`E_ABORT`, `COPYENGINE_E_USER_CANCELLED`, `_CANCELLED`)?
fn is_cancel(hr: HRESULT) -> bool {
    matches!(hr.0 as u32, 0x8000_4004 | 0x8027_0000 | 0x8027_0001)
}

pub fn item(path: &Path) -> Result<IShellItem> {
    let wide = wide_path(path);
    unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let p = item.GetDisplayName(kind).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

/// Lo que pasó con cada elemento.
#[derive(Clone, Debug, Default)]
struct Record {
    source: Option<PathBuf>,
    /// Ruta del elemento resultante (en la papelera: su nombre de análisis en el Shell).
    created: Option<String>,
}

#[implement(IFileOperationProgressSink)]
#[derive(Default)]
struct Recorder {
    log: RefCell<Vec<Record>>,
    /// El primer error con que el Shell dio por fallido un elemento (`Post*Item` con `hr` de error).
    failure: Cell<Option<HRESULT>>,
}

fn recorder_log(sink: &IFileOperationProgressSink) -> Vec<Record> {
    // El objeto vive en este hilo: se recupera la implementación para leer lo anotado.
    let imp: &Recorder = unsafe { sink.as_impl() };
    imp.log.borrow().clone()
}

/// El primer error que el Shell dio para un elemento, si lo hubo.
fn recorder_failure(sink: &IFileOperationProgressSink) -> Option<HRESULT> {
    let imp: &Recorder = unsafe { sink.as_impl() };
    imp.failure.get()
}

impl Recorder_Impl {
    fn record(&self, hr: HRESULT, source: Ref<IShellItem>, created: Ref<IShellItem>, kind: SIGDN) {
        if hr.is_err() {
            if self.failure.get().is_none() {
                self.failure.set(Some(hr));
            }
            return;
        }
        let source = source.as_ref().and_then(|i| display_name(i, SIGDN_FILESYSPATH)).map(PathBuf::from);
        let created = created.as_ref().and_then(|i| display_name(i, kind));
        self.log.borrow_mut().push(Record { source, created });
    }
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Recorder_Impl {
    fn StartOperations(&self) -> Result<()> {
        Ok(())
    }
    fn FinishOperations(&self, _hr: HRESULT) -> Result<()> {
        Ok(())
    }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostRenameItem(&self, _: u32, item: Ref<IShellItem>, _: &PCWSTR, hr: HRESULT, created: Ref<IShellItem>) -> Result<()> {
        self.record(hr, item, created, SIGDN_FILESYSPATH);
        Ok(())
    }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostMoveItem(&self, _: u32, item: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, hr: HRESULT, created: Ref<IShellItem>) -> Result<()> {
        self.record(hr, item, created, SIGDN_FILESYSPATH);
        Ok(())
    }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostCopyItem(&self, _: u32, item: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, hr: HRESULT, created: Ref<IShellItem>) -> Result<()> {
        self.record(hr, item, created, SIGDN_FILESYSPATH);
        Ok(())
    }
    fn PreDeleteItem(&self, _: u32, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn PostDeleteItem(&self, _: u32, item: Ref<IShellItem>, hr: HRESULT, created: Ref<IShellItem>) -> Result<()> {
        // Al reciclar, `created` es el elemento dentro de la papelera.
        self.record(hr, item, created, SIGDN_DESKTOPABSOLUTEPARSING);
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, hr: HRESULT, created: Ref<IShellItem>) -> Result<()> {
        self.record(hr, Ref::default(), created, SIGDN_FILESYSPATH);
        Ok(())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> Result<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> Result<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un archivo abierto sin compartir (como lo tiene Excel) que falla al renombrar: el
    /// `OpResult` nombra a quien lo tiene (acá, este mismo proceso). Se prueba `op_error`, lo que
    /// arma `spawn` al fallar, porque el `IFileOperation` real pide una ventana y un hilo COM.
    #[test]
    fn rename_of_a_held_file_reports_the_holder() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("xdir-win-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.txt");
        std::fs::write(&a, "a").unwrap();
        let _open = std::fs::OpenOptions::new().read(true).share_mode(0).open(&a).unwrap();
        let op = Op::Rename { path: a.clone(), new_name: "b.txt".into() };
        // ERROR_SHARING_VIOLATION, como lo devuelve el Shell.
        let sharing = windows::core::Error::from(HRESULT(0x8007_0020_u32 as i32));
        let (notice, _detail, in_use) = op_error(&op, &sharing);
        assert!(notice.contains("lo está usando otro programa"), "{notice}");
        let in_use = in_use.expect("el archivo está en uso");
        assert_eq!(in_use.op, op);
        assert_eq!(in_use.items.len(), 1);
        assert_eq!(in_use.items[0].path, a);
        assert!(in_use.items[0].holders.iter().any(|h| h.pid == std::process::id()), "{in_use:?}");
        // Otro error, o un archivo libre, no consultan ni informan nada.
        let denied = windows::core::Error::from(HRESULT(0x8007_0005_u32 as i32));
        assert_eq!(op_error(&op, &denied).2, None);
        drop(_open);
        assert_eq!(op_error(&op, &sharing).2, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// «Carpeta nueva» donde Windows no deja crear nada (issue #72: el acceso controlado a carpetas
    /// da «no se encuentra»; acá, un permiso denegado): `run` devuelve el error del Shell en vez de
    /// mostrar su cartel (que con el padre redirigido decía «Documentos ya no está en C:\Documentos»)
    /// y dar la operación por cancelada, así `op_error` arma el aviso de xdir.
    #[test]
    fn new_folder_where_windows_refuses_returns_the_error() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let dir = std::env::temp_dir().join(format!("xdir-win-deny-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let icacls = |args: &[&str]| assert!(std::process::Command::new("icacls").arg(&dir).args(args).output().unwrap().status.success());
        // Todos (S-1-1-0): sin crear archivos ni subcarpetas.
        icacls(&["/deny", "*S-1-1-0:(WD,AD)"]);
        let r = run(HWND::default(), Op::NewFolder { parent: dir.clone() });
        icacls(&["/remove:d", "*S-1-1-0"]);
        let e = r.err().expect("Windows no dejó crear la carpeta");
        // El Shell lo da como COPYENGINE_E_ACCESS_DENIED_DEST (0x80270022), no 0x80070005.
        assert_eq!(super::super::errors::hr_kind(e.code().0 as u32, ""), ErrKind::Denied, "{e:?}");
        let (notice, _, _) = op_error(&Op::NewFolder { parent: dir.clone() }, &e);
        assert!(notice.contains("No tenés permiso"), "{notice}");
        assert!(std::fs::read_dir(&dir).unwrap().next().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// «Crear acceso directo»: «a.txt - Acceso directo.lnk» (y « (2)»), que `link_target` resuelve.
    #[test]
    fn lnk_roundtrip() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let dir = std::env::temp_dir().join(format!("xdir-win-lnk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.txt");
        std::fs::write(&a, "a").unwrap();
        let r = create_shortcuts(std::slice::from_ref(&a)).unwrap();
        let lnk = dir.join("a.txt - Acceso directo.lnk");
        assert_eq!(r.error, None);
        assert_eq!((r.focus.clone(), r.rename_after), (Some(lnk.clone()), true));
        assert_eq!(r.undo, Some(Undo::Created(vec![lnk.clone()])));
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap();
        assert_eq!(crate::shell::win32::link_target(&lnk).map(|t| canon(&t)), Some(canon(&a)));
        assert_eq!(crate::shell::win32::link_target(&a), None);
        let r = create_shortcuts(std::slice::from_ref(&a)).unwrap();
        assert_eq!(r.focus, Some(dir.join("a.txt - Acceso directo (2).lnk")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

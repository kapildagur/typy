//! The files a run writes, each written whole at once (CLI-45).

use std::fs::Permissions;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use typy_diagnostics::Diagnostic;

use crate::diagnostics::unwritable;

/// Writes `bytes` to the file `path`: to a new file beside it, then renamed to `path`,
/// which it replaces, so a reader never sees half of it and a failed write leaves `path`
/// as it was. The file may be read and written by everyone the process's umask allows,
/// as a file a command writes usually is.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), Diagnostic> {
    let folder = path.parent().unwrap_or(Path::new(""));
    tempfile::Builder::new()
        .prefix(".typy-")
        .permissions(Permissions::from_mode(0o666))
        .tempfile_in(folder)
        .and_then(|mut file| file.write_all(bytes).map(|()| file))
        .and_then(|file| file.persist(path).map_err(|error| error.error))
        .map(drop)
        .map_err(|error| unwritable(path, &error))
}

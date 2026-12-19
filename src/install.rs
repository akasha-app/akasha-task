use akasha_task::{Result, TaskError};
use serde_json::{Value, json};
use std::io::{ErrorKind, Write};
use std::path::Path;

const NAME: &str = "akasha-task";
const SKILL: &str = include_str!("../skills/akasha-task/SKILL.md");

pub fn skills(dir: &Path) -> Result<Value> {
    let folder = dir.join(NAME);
    let file = folder.join("SKILL.md");
    match std::fs::read(&file) {
        Ok(existing) if existing == SKILL.as_bytes() => {
            return Ok(json!({ "installed": [], "unchanged": [NAME] }));
        }
        Ok(_) => return Err(TaskError::SkillConflict),
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
        Err(_) => {}
    }
    std::fs::create_dir_all(&folder)?;
    // Appears complete or not at all, and never in place of a file somebody
    // else created in the meantime.
    let mut staged = tempfile::NamedTempFile::new_in(&folder)?;
    staged.write_all(SKILL.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let readable = std::fs::Permissions::from_mode(0o644);
        staged.as_file().set_permissions(readable)?;
    }
    match staged.persist_noclobber(&file) {
        Ok(_) => Ok(json!({ "installed": [NAME], "unchanged": [] })),
        Err(failed) if failed.error.kind() == ErrorKind::AlreadyExists => {
            Err(TaskError::SkillConflict)
        }
        Err(failed) => Err(failed.error.into()),
    }
}

use std::{
    ffi::{CString, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{self, NonNull},
};

use crate::{Error, Preferences, Profile, ProfileId, ProfileInput, Result, State};

use super::{new_id, now, runtime};

#[link(name = "sqlite3")]
unsafe extern "C" {
    fn sqlite3_open_v2(
        path: *const c_char,
        db: *mut *mut c_void,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_exec(
        db: *mut c_void,
        sql: *const c_char,
        callback: *const c_void,
        arg: *mut c_void,
        error: *mut *mut c_char,
    ) -> c_int;
    fn sqlite3_prepare_v2(
        db: *mut c_void,
        sql: *const c_char,
        bytes: c_int,
        statement: *mut *mut c_void,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_finalize(statement: *mut c_void) -> c_int;
    fn sqlite3_step(statement: *mut c_void) -> c_int;
    fn sqlite3_bind_text(
        statement: *mut c_void,
        index: c_int,
        value: *const c_char,
        bytes: c_int,
        destructor: Option<unsafe extern "C" fn(*mut c_void)>,
    ) -> c_int;
    fn sqlite3_bind_int64(statement: *mut c_void, index: c_int, value: i64) -> c_int;
    fn sqlite3_bind_null(statement: *mut c_void, index: c_int) -> c_int;
    fn sqlite3_column_text(statement: *mut c_void, column: c_int) -> *const c_char;
    fn sqlite3_column_bytes(statement: *mut c_void, column: c_int) -> c_int;
    fn sqlite3_column_int64(statement: *mut c_void, column: c_int) -> i64;
    fn sqlite3_column_type(statement: *mut c_void, column: c_int) -> c_int;
}

const READWRITE_CREATE_NOFOLLOW: c_int = 0x0100_0006;
const ROW: c_int = 100;
const DONE: c_int = 101;
const NULL: c_int = 5;
const SELECT: &str = "SELECT id, name, description, engine, created_at, updated_at, last_launch, last_error, archived FROM profiles";

pub struct Store(NonNull<c_void>, PathBuf);
struct Statement(NonNull<c_void>);

enum Param<'a> {
    Text(&'a str),
    Int(i64),
    Null,
}
use Param::{Int, Text};

impl Store {
    pub fn open(root: &Path) -> Result<Self> {
        let file = root.join("profiles.sqlite3");
        let path = CString::new(file.as_os_str().as_bytes())
            .map_err(|_| Error::Invalid("Invalid database path"))?;
        let mut db = ptr::null_mut();
        // SQLite owns the handle, including when open returns an error and provides a handle.
        let status = unsafe {
            sqlite3_open_v2(
                path.as_ptr(),
                &mut db,
                READWRITE_CREATE_NOFOLLOW,
                ptr::null(),
            )
        };
        let store = Self(
            NonNull::new(db)
                .ok_or_else(|| Error::Storage("Cannot allocate a database connection".into()))?,
            root.to_owned(),
        );
        store.ok(status)?;
        store.ok(unsafe { sqlite3_busy_timeout(store.0.as_ptr(), 4_000) })?;
        store.exec("PRAGMA trusted_schema=OFF")?;
        const MIGRATIONS: &[&str] = &[
            include_str!("../../migrations/001.sql"),
            include_str!("../../migrations/002.sql"),
        ];
        let latest = MIGRATIONS.len();
        if store.version()? != latest {
            store.exec("BEGIN IMMEDIATE")?;
            let version = store.version()?;
            if version > latest {
                return Err(Error::Storage("Unsupported schema version".into()));
            }
            for migration in &MIGRATIONS[version..] {
                store.exec(migration)?;
            }
            store.exec(&format!("PRAGMA user_version = {latest}"))?;
            store.exec("COMMIT")?;
        }
        Ok(store)
    }

    fn version(&self) -> Result<usize> {
        self.query("PRAGMA user_version", &[], |row| {
            usize::try_from(row.int(0)).map_err(|_| Error::Storage("Invalid schema version".into()))
        })?
        .pop()
        .ok_or_else(|| Error::Storage("Database schema version is unavailable".into()))
    }

    pub fn check(&self) -> Result<bool> {
        Ok(self.query("PRAGMA quick_check(1)", &[], |row| row.required_text(0))? == ["ok"])
    }

    pub fn list(&self) -> Result<Vec<Profile>> {
        let mut profiles = self.query(
            &format!("{SELECT} ORDER BY created_at DESC, id"),
            &[],
            read_profile,
        )?;
        for profile in &mut profiles {
            profile.state = runtime::state(&self.1, &profile.id);
        }
        Ok(profiles)
    }

    pub fn require(&self, id: &ProfileId) -> Result<Profile> {
        self.query(
            &format!("{SELECT} WHERE id = ?"),
            &[Text(id.as_str())],
            read_profile,
        )?
        .pop()
        .ok_or(Error::Missing)
    }

    pub fn inspect(&self, id: &ProfileId) -> Result<Profile> {
        let mut profile = self.require(id)?;
        profile.state = runtime::state(&self.1, id);
        Ok(profile)
    }

    pub fn create(&self, input: ProfileInput) -> Result<Profile> {
        let id = new_id()?;
        let timestamp = now();
        self.query(
            "INSERT INTO profiles (id, name, description, engine, created_at, updated_at)
                    VALUES (?, ?, ?, ?, ?, ?)",
            &[
                Text(id.as_str()),
                Text(&input.name),
                Text(&input.description),
                Text(&input.engine.to_string()),
                Int(timestamp),
                Int(timestamp),
            ],
            |_| Ok(()),
        )?;
        self.require(&id)
    }

    pub fn update(&self, id: &ProfileId, input: ProfileInput) -> Result<()> {
        self.query(
            "UPDATE profiles SET name=?, description=?, engine=?, updated_at=? WHERE id=?",
            &[
                Text(&input.name),
                Text(&input.description),
                Text(&input.engine.to_string()),
                Int(now()),
                Text(id.as_str()),
            ],
            |_| Ok(()),
        )?;
        Ok(())
    }

    pub fn archive(&self, id: &ProfileId, archived: bool) -> Result<()> {
        self.require(id)?;
        self.query(
            "UPDATE profiles SET archived=?, updated_at=? WHERE id=?",
            &[Int(i64::from(archived)), Int(now()), Text(id.as_str())],
            |_| Ok(()),
        )?;
        Ok(())
    }

    pub fn mark_launch(&self, id: &ProfileId) -> Result<()> {
        self.query(
            "UPDATE profiles SET last_launch=?, last_error=NULL WHERE id=?",
            &[Int(now()), Text(id.as_str())],
            |_| Ok(()),
        )?;
        Ok(())
    }

    pub fn mark_exit(&self, id: &ProfileId, error: Option<&str>) -> Result<()> {
        self.query(
            "UPDATE profiles SET last_error=? WHERE id=?",
            &[error.map_or(Param::Null, Text), Text(id.as_str())],
            |_| Ok(()),
        )?;
        Ok(())
    }

    fn ok(&self, code: i32) -> Result<()> {
        if code == 0 {
            return Ok(());
        }
        Err(Error::Storage(format!(
            "SQLite operation returned code {code}"
        )))
    }

    pub fn preferences(&self) -> Result<Preferences> {
        let values = self.query(
            "SELECT settings FROM ui_preferences WHERE id=1",
            &[],
            |row| row.required_text(0),
        )?;
        values.first().map_or_else(
            || Ok(Preferences::default()),
            |settings| Ok(serde_json::from_str(settings)?),
        )
    }

    pub fn save_preferences(&self, preferences: &Preferences) -> Result<()> {
        self.query("INSERT INTO ui_preferences (id, settings) VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET settings=excluded.settings",
            &[Text(&serde_json::to_string(preferences)?)], |_| Ok(()))?;
        Ok(())
    }

    fn exec(&self, sql: &str) -> Result<()> {
        let sql = CString::new(sql).expect("SQL constants have no NUL bytes");
        self.ok(unsafe {
            sqlite3_exec(
                self.0.as_ptr(),
                sql.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        })
    }

    fn query<T>(
        &self,
        sql: &str,
        params: &[Param<'_>],
        mut read: impl FnMut(&Statement) -> Result<T>,
    ) -> Result<Vec<T>> {
        let sql = CString::new(sql).expect("SQL templates have no NUL bytes");
        let mut raw = ptr::null_mut();
        self.ok(unsafe {
            sqlite3_prepare_v2(self.0.as_ptr(), sql.as_ptr(), -1, &mut raw, ptr::null_mut())
        })?;
        let statement = Statement(NonNull::new(raw).ok_or(Error::Invalid("Empty SQL statement"))?);
        for (position, parameter) in params.iter().enumerate() {
            let index = (position + 1) as c_int;
            // SQLITE_STATIC: borrowed params outlive stepping and finalizing this statement.
            self.ok(unsafe {
                match parameter {
                    Text(value) => sqlite3_bind_text(
                        statement.0.as_ptr(),
                        index,
                        value.as_ptr().cast(),
                        value.len() as c_int,
                        None,
                    ),
                    Int(value) => sqlite3_bind_int64(statement.0.as_ptr(), index, *value),
                    Param::Null => sqlite3_bind_null(statement.0.as_ptr(), index),
                }
            })?;
        }
        let mut values = Vec::new();
        loop {
            match unsafe { sqlite3_step(statement.0.as_ptr()) } {
                ROW => values.push(read(&statement)?),
                DONE => return Ok(values),
                code => self.ok(code)?,
            }
        }
    }
}

impl Statement {
    fn int(&self, column: c_int) -> i64 {
        unsafe { sqlite3_column_int64(self.0.as_ptr(), column) }
    }

    fn is_null(&self, column: c_int) -> bool {
        unsafe { sqlite3_column_type(self.0.as_ptr(), column) == NULL }
    }

    fn text(&self, column: c_int) -> Result<Option<String>> {
        if self.is_null(column) {
            return Ok(None);
        }
        let value = unsafe { sqlite3_column_text(self.0.as_ptr(), column) };
        if value.is_null() {
            return Err(Error::Storage("Unable to read text column".into()));
        }
        let length = unsafe { sqlite3_column_bytes(self.0.as_ptr(), column) };
        // The statement remains live while copying this SQLite-owned column buffer.
        let bytes = unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length as usize) };
        let text = std::str::from_utf8(bytes)
            .map_err(|_| Error::Storage("Invalid database text encoding".into()))?;
        Ok(Some(text.to_owned()))
    }

    fn required_text(&self, column: c_int) -> Result<String> {
        self.text(column)?
            .ok_or_else(|| Error::Storage("Missing required column".into()))
    }
}

fn read_profile(row: &Statement) -> Result<Profile> {
    Ok(Profile {
        id: ProfileId::try_from(row.required_text(0)?)?,
        name: row.required_text(1)?,
        description: row.required_text(2)?,
        engine: row.required_text(3)?.parse()?,
        created_at: row.int(4),
        updated_at: row.int(5),
        last_launch: (!row.is_null(6)).then(|| row.int(6)),
        last_error: row.text(7)?,
        archived: row.int(8) != 0,
        state: State::Stopped,
    })
}

impl Drop for Store {
    fn drop(&mut self) {
        unsafe { sqlite3_close(self.0.as_ptr()) };
    }
}
impl Drop for Statement {
    fn drop(&mut self) {
        unsafe { sqlite3_finalize(self.0.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Theme, View};

    #[test]
    fn upgrades_existing_v1_database_and_persists_preferences() {
        let root =
            std::env::temp_dir().join(format!("void-storage-{}", new_id().unwrap().as_str()));
        super::super::private_dir(&root).unwrap();
        let store = Store::open(&root).unwrap();
        let profile = store
            .create(ProfileInput {
                name: "Migration fixture".into(),
                description: String::new(),
                engine: Engine::Firefox,
            })
            .unwrap();
        store
            .exec("DROP TABLE ui_preferences; PRAGMA user_version=1;")
            .unwrap();
        drop(store);

        let store = Store::open(&root).unwrap();
        assert_eq!(store.version().unwrap(), 2);
        assert_eq!(
            store.require(&profile.id).unwrap().name,
            "Migration fixture"
        );
        assert!(matches!(store.preferences().unwrap().theme, Theme::Dark));
        store
            .save_preferences(&Preferences {
                theme: Theme::Tokyo,
                view: View::Grid,
            })
            .unwrap();
        drop(store);

        let store = Store::open(&root).unwrap();
        let preferences = store.preferences().unwrap();
        assert!(matches!(preferences.theme, Theme::Tokyo));
        assert!(matches!(preferences.view, View::Grid));
        drop(store);
        std::fs::remove_dir_all(root).unwrap();
    }
}

use std::fmt::Display;

use mlua::{Error, Result as LuaResult};

pub trait ResultExt<T> {
    fn lua_err(self, context: &str) -> LuaResult<T>;
}

impl<T, E: Display> ResultExt<T> for Result<T, E> {
    fn lua_err(self, context: &str) -> LuaResult<T> {
        self.map_err(|e| Error::external(format!("{context}: {e}")))
    }
}

#[macro_export]
macro_rules! register_fns {
    ($lua:expr, $table:expr, { $($name:literal => $body:expr),+ $(,)? }) => {
        $( $table.set($name, $lua.create_function($body)?)?; )+
    };
}

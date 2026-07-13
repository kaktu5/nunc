use std::fmt::Display;

use mlua::{Error, FromLuaMulti, IntoLuaMulti, Lua, MaybeSend, Result as LuaResult, Table};

pub trait TableExt {
    fn register_fn<A, R, F>(&self, lua: &Lua, name: &str, f: F) -> LuaResult<()>
    where
        A: FromLuaMulti,
        R: IntoLuaMulti,
        F: Fn(&Lua, A) -> LuaResult<R> + MaybeSend + 'static;
}

impl TableExt for Table {
    fn register_fn<A, R, F>(&self, lua: &Lua, name: &str, f: F) -> LuaResult<()>
    where
        A: FromLuaMulti,
        R: IntoLuaMulti,
        F: Fn(&Lua, A) -> LuaResult<R> + MaybeSend + 'static,
    {
        self.set(name, lua.create_function(f)?)
    }
}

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
        $( $table.register_fn($lua, $name, $body)?; )+
    };
}

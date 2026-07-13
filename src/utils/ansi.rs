use anyhow::{Context as _, Result, bail};
use mlua::Value;

#[rustfmt::skip]
pub const COLOR_NAMES: [&str; 16] = [
    "black", "red", "green", "yellow",
    "blue", "magenta", "cyan", "white",
    "bright_black", "bright_red", "bright_green", "bright_yellow",
    "bright_blue", "bright_magenta", "bright_cyan", "bright_white",
];

#[inline]
fn color_to_code(value: &Value, fg: bool) -> Result<String> {
    let prefix = if fg { 38_u8 } else { 48_u8 };

    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "any other mlua::Value, is an invalid color type"
    )]
    match value {
        &Value::Integer(n) => {
            if !(0..=255).contains(&n) {
                bail!("color number must be 0..255, got {n}");
            }
            Ok(format!("{prefix};5;{n}"))
        },
        &Value::String(ref s) => {
            let str = s.to_str()?;
            let hex = str
                .strip_prefix('#')
                .with_context(|| format!("expected a number (0-255) or hex string #rrggbb, got {str}"))?;

            if hex.len() != 6 {
                bail!("hex color must be #rrggbb, got {str}");
            }

            let rgb = u32::from_str_radix(hex, 16).with_context(|| format!("invalid hex color: {str}"))?;
            #[expect(
                clippy::cast_possible_truncation,
                reason = "intentional truncation to split a 24-bit color into 8-bit RGB components"
            )]
            let (r, g, b) = { ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8) };

            Ok(format!("{prefix};2;{r};{g};{b}"))
        },
        other => bail!(
            "expected a number (0-255) or hex string #rrggbb, got `{}`",
            other.type_name()
        ),
    }
}

#[inline]
pub fn color_to_fg_code(value: &Value) -> Result<String> {
    color_to_code(value, true)
}

#[inline]
pub fn color_to_bg_code(value: &Value) -> Result<String> {
    color_to_code(value, false)
}

#[inline]
pub fn wrap(code: &str, text: &str) -> String {
    let reopened = text.replace("\x1b[0m", &format!("\x1b[0m\x1b[{code}m"));
    format!("\x1b[{code}m{reopened}\x1b[0m")
}

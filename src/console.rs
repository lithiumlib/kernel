use alloc::string::{String, ToString};
use crate::println;


pub fn readline() -> String {
    let mut buf = String::new();
    loop {
        let c_option = sbi::legacy::console_getchar();
        match c_option {
            None => continue,
            Some(c) => match c {
                b'\n' | b'\r' => {
                    prints("\n");
                    break;
                }
                _ => {
                    let ch = c as char;
                    buf.push(ch);
                    prints(&ch.to_string());
                }
            }
        }
    }
    buf
}


pub fn prints(t: &str) {
    for c in t.chars() {
        sbi::legacy::console_putchar(c.try_into().unwrap_or(b'?'));
    }
}


struct Writer {}

pub fn print_args(t: core::fmt::Arguments) {
    use core::fmt::Write;
    let mut writer = Writer {};
    writer.write_fmt(t).unwrap();
}

impl core::fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        prints(s);
        Ok(())
    }
}

macro_rules! print {
    ($fmt:literal$(, $($arg:tt)+)?) => {
        $crate::console::print_args(format_args!($fmt $(,$($arg)+)?))
    };
}

#[macro_export]
macro_rules! println {
    ($fmt:literal$(, $($arg: tt)+)?) => {{
        $crate::console::print_args(format_args!($fmt $(,$($arg)+)?));
        $crate::console::prints("\n");
    }};
    () => {
        $crate::console::print("\n");
    }
}


pub fn shutdown() -> ! {
    let _ = sbi::system_reset::system_reset(
        sbi::system_reset::ResetType::Shutdown,
        sbi::system_reset::ResetReason::NoReason,
    );
    unreachable!("System reset failed");
}

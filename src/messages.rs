use colored::Colorize;
use std::io;
use std::io::Write;

pub fn info_msg(msg: &str) {
    println!("{} {}", "==>".green(), msg);
}

pub fn info_msg2(msg: &str) {
    println!("{} {}", "  ->".blue(), msg);
}

pub fn err_msg(msg: &str) {
    println!("{} {} {}", "==>".red(), "错误: ".red(), msg);
}

pub fn warn_msg(msg: &str) {
    println!("{} {} {}", "==>".yellow(), "警告: ".yellow(), msg);
}

/// 询问用户是否继续
///
/// - 输入 `y` / `Y` → 返回 true
/// - 输入 `n` / `N` → 返回 false
/// - 其他输入或直接回车 → 继续询问
pub fn ask_yes_no(msg: &str) -> bool {
    loop {
        print!("{} {} [Y/n] ", "==>".magenta(), msg);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("读取输入失败");

        let input = input.trim().to_lowercase();

        match input.as_str() {
            "y" => return true,
            "n" => return false,
            "" => {
                // 直接回车，再次询问
                warn_msg("输入不能为空，请重新输入。");
            }
            _ => {
                warn_msg("无效输入，请输入 y 或 n。");
            }
        }
    }
}

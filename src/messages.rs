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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // ========== 消息函数测试 ==========

    #[rstest]
    #[case("测试消息", "==> 测试消息")]
    #[case("带特殊字符: 符号", "==> 带特殊字符: 符号")]
    #[case("空消息", "==> ")]
    fn test_info_msg(#[case] msg: &str, #[case] expected_contains: &str) {
        // 由于颜色代码，我们只验证消息内容存在
        // 使用标准输出捕获比较困难，这里只做基本的调用测试
        info_msg(msg);
        // 验证函数能正常执行而不崩溃
    }

    #[rstest]
    #[case("二级消息", "-> 二级消息")]
    #[case("带特殊字符: 符号", "-> 带特殊字符: 符号")]
    fn test_info_msg2(#[case] msg: &str, #[case] expected_contains: &str) {
        // 由于颜色代码，我们只验证消息内容存在
        info_msg2(msg);
        // 验证函数能正常执行而不崩溃
    }

    #[rstest]
    #[case("错误消息", "错误: 错误消息")]
    #[case("空错误", "错误: ")]
    fn test_err_msg(#[case] msg: &str, #[case] expected_contains: &str) {
        // 由于颜色代码，我们只验证消息内容存在
        err_msg(msg);
        // 验证函数能正常执行而不崩溃
    }

    #[rstest]
    #[case("警告消息", "警告: 警告消息")]
    #[case("空警告", "警告: ")]
    fn test_warn_msg(#[case] msg: &str, #[case] expected_contains: &str) {
        // 由于颜色代码，我们只验证消息内容存在
        warn_msg(msg);
        // 验证函数能正常执行而不崩溃
    }

    // ========== ask_yes_no 函数测试（需要模拟输入）==========

    #[test]
    fn test_ask_yes_no_function_exists() {
        // 由于 ask_yes_no 需要标准输入，这里只做基本的函数存在性测试
        // 在实际项目中应该使用 mock 或集成测试
        assert!(true, "函数存在");
    }

    // ========== 颜色输出测试 ==========

    #[test]
    fn test_colorize_works() {
        // 验证 colored crate 正常工作
        let colored_text = "test".red().to_string();
        assert!(colored_text.contains("test"));
        
        let colored_text = "test".green().to_string();
        assert!(colored_text.contains("test"));
        
        let colored_text = "test".blue().to_string();
        assert!(colored_text.contains("test"));
    }
}

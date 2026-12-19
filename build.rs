use vergen_gix::{Emitter, Gix};

fn main() {
    // 构建时注入 git 提交信息：发出 cargo:rustc-env=VERGEN_GIT_* 环境变量，
    // 代码中用 option_env!("VERGEN_GIT_SHA") 等读取；
    // 不在 git 仓库中构建时这些变量会被跳过（仅打印警告），代码侧回退为 "unknown"。
    let git = Gix::builder()
        .branch(true)
        .sha(true) // 短 SHA
        .commit_timestamp(true)
        .commit_message(true)
        .dirty(false) // 未跟踪文件不算 dirty
        .build();
    Emitter::default()
        .add_instructions(&git)
        .expect("收集 git 信息失败")
        .emit()
        .expect("输出 git 信息失败");

    embed_resource::compile("data/nbget.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

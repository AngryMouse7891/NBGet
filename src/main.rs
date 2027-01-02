use clap::{Parser, Subcommand};
mod download;
mod messages;
mod updater;
use chrono::Local;
use colored::Colorize;
use percent_encoding::percent_decode_str;
use std::path::PathBuf;
use std::process::exit;
use std::time::Instant;
use url::Url;
use webbrowser;

#[cfg(test)]
mod tests;

static ASCII_LOGO: &str = r#"
  _  _     ___     ___             _     
 | \| |   | _ )   / __|    ___    | |_   
 | .` |   | _ \  | (_ |   / -_)   |  _|  
 |_|\_|   |___/   \___|   \___|   _\__|  
_|"""""|_|"""""|_|"""""|_|"""""|_|"""""| 
"`-0-0-'"`-0-0-'"`-0-0-'"`-0-0-'"`-0-0-' "#;

fn get_filename_from_url(url_str: &str) -> Option<String> {
    let url = Url::parse(url_str).ok()?;
    let last_segment = url.path_segments()?.last()?;

    if last_segment.is_empty() {
        return None;
    }

    // 解码百分号编码，处理非 UTF-8 的容错
    let decoded = percent_decode_str(last_segment)
        .decode_utf8()
        .map(|s| s.into_owned())
        .unwrap_or_else(|_| last_segment.to_string());

    Some(decoded)
}

#[derive(Parser, Debug)]
#[command(name="nbget", author, version, about, long_about = None, subcommand_required(false), allow_external_subcommands(true))]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
    /// 指定要下载的URL
    url: Option<String>,
    /// 输出文件名，如果目标是一个目录则保存到目录中
    #[arg(short, long)]
    out: Option<String>,
    /// 设置连接与读取超时（秒）
    #[arg(short = 'T', long, default_value_t = 15)]
    timeout: u64,
    /// 设置是否显示时间
    #[arg(long, default_value_t = false)]
    display_time: bool,
    /// 设置是否禁用进度条
    #[arg(long, default_value_t = false)]
    no_progress: bool,
    /// 不要下载已存在将被覆盖的文件
    #[arg(long, default_value_t = false)]
    no_clobber: bool,
    /// 设置是否禁用显示ASCII艺术字和版本等信息
    #[arg(long, default_value_t = false)]
    nologo: bool,
    /// 自定义请求头，格式: "Key: Value"，可多次使用
    #[arg(short = 'H', long = "header", value_parser = parse_header)]
    headers: Vec<(String, String)>,
    /// 指定下载UA
    #[arg(short='A', long, default_value_t = format!("NBGet/{}",env!("CARGO_PKG_VERSION")))]
    user_agent: String,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 检查更新
    Update,
}

fn parse_header(s: &str) -> Result<(String, String), String> {
    if let Some(colon_pos) = s.find(':') {
        let key = s[..colon_pos].trim().to_string();
        let value = s[colon_pos + 1..].trim().to_string();
        Ok((key, value))
    } else {
        Err("Header 格式错误，应为 'Key: Value'".to_string())
    }
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    if !args.nologo {
        // Git 提交信息由 vergen-gix 在构建时注入（见 build.rs）；
        // 不在 git 仓库中构建时变量不会发出，回退为 "unknown"
        let commit = option_env!("VERGEN_GIT_SHA").unwrap_or("unknown");
        let branch = option_env!("VERGEN_GIT_BRANCH").unwrap_or("unknown");
        let commit_time = option_env!("VERGEN_GIT_COMMIT_TIMESTAMP").unwrap_or("unknown");
        // vergen 会把提交信息中的换行转义为 \n，这里只展示主题行
        let _commit_msg = option_env!("VERGEN_GIT_COMMIT_MESSAGE").map_or("unknown", |m| {
            m.split_once("\\n").map_or(m, |(head, _)| head)
        });
        let dirty_mark = if option_env!("VERGEN_GIT_DIRTY") == Some("true") {
            " (dirty)"
        } else {
            ""
        };
        println!(
            "
        {}{}\n
Version    {}
Commit     {}{}
Branch     {}
CommitTime {}
Authors    {}
Repo       {}
License    {}\n",
            ASCII_LOGO.blue(),
            env!("CARGO_PKG_DESCRIPTION").blue(),
            env!("CARGO_PKG_VERSION").green(),
            commit.green(),
            dirty_mark.red(),
            branch.green(),
            commit_time.green(),
            env!("CARGO_PKG_AUTHORS").green(),
            env!("CARGO_PKG_REPOSITORY").green(),
            env!("CARGO_PKG_LICENSE").green()
        );
    }
    match args.command {
        Some(Commands::Update) => {
            messages::info_msg("开始检查更新……");
            messages::info_msg2("通过GitHub API获取最新版本……");
            let latest_release = updater::fetch_latest_release("AngryMouse7891", "NBGet")
                .await
                .unwrap();
            let latest = latest_release.tag_name.as_str();
            messages::info_msg2("与当前版本比较……");
            let islatest: bool = updater::is_latest(latest).await.unwrap();
            if islatest {
                messages::info_msg(
                    format!("已是最新版本（{}）！", env!("CARGO_PKG_VERSION").green()).as_str(),
                );
            } else {
                messages::info_msg(
                    format!(
                        "发现新版本！（{} -> {}）",
                        env!("CARGO_PKG_VERSION").red(),
                        latest.green()
                    )
                    .as_str(),
                );
                let openweb = messages::ask_yes_no("打开最新版下载页面吗？");
                if openweb {
                    messages::info_msg2("打开最新版下载页面……");
                    if webbrowser::open(
                        format!(
                            "https://github.com/AngryMouse7891/NBGet/releases/tag/{}",
                            latest
                        )
                        .as_str(),
                    )
                    .is_ok()
                    {
                        messages::info_msg("已打开最新版下载页面");
                    } else {
                        messages::err_msg("打开最新版下载页面失败！");
                    }
                }
            }
            return;
        }
        // 未来扩展其他子命令时在此添加分支
        #[allow(unreachable_patterns)]
        Some(_) => {}
        None => {}
    }
    let url_str = args.url.as_ref().unwrap().as_str();
    let now = Local::now();
    messages::info_msg(format!("开始下载：{} （{}）", url_str, now).as_str());
    // 如果 -o 指定的路径是目录，则将文件名保存到该目录下；
    // 否则直接使用 -o 的值或从 URL 中提取的文件名
    let out_path: PathBuf = args
        .out
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            // -o 未提供时，尝试从 URL 中提取文件名
            get_filename_from_url(url_str).map(PathBuf::from)
        })
        .unwrap_or_else(|| {
            // 兜底：URL 也没有可提取的文件名时，用 URL 最后一段或 "download"
            PathBuf::from("download")
        });

    // 判断 out_path 是否为目录，若是则拼接文件名
    let out_path = if out_path.is_dir() {
        let filename = get_filename_from_url(url_str).unwrap_or_else(|| "download".to_string());
        out_path.join(filename)
    } else {
        out_path.clone()
    };

    // 如果目标路径已存在，处理冲突
    if out_path.exists() {
        if args.no_clobber {
            messages::warn_msg("文件已存在，将不会下载……");
            exit(0);
        }
        let suffix = "_";
        let out_path_with_suffix = out_path.with_file_name(format!(
            "{}{}",
            out_path.file_stem().unwrap_or_default().to_string_lossy(),
            suffix
        ));
        // 保留原始扩展名
        let out_path_with_suffix = if let Some(ext) = out_path.extension() {
            out_path.with_file_name(format!(
                "{}.{}",
                out_path_with_suffix
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy(),
                ext.to_string_lossy()
            ))
        } else {
            out_path_with_suffix
        };
        messages::warn_msg(
            format!("文件已存在，将会命名为{}……", out_path_with_suffix.display()).as_str(),
        );
        out_path_with_suffix
    } else {
        out_path.clone()
    };

    let outfile = out_path.to_string_lossy().to_string();

    messages::info_msg2(format!("📂 正在保存至{}……", outfile).as_str());

    let start = Instant::now();
    let download_result = download::download_file(
        url_str,
        outfile.as_str(),
        args.timeout,
        args.headers,
        args.user_agent.as_str(),
        args.no_progress,
    )
    .await;

    match download_result {
        Ok(_v) => {
            let duration = start.elapsed();
            if args.display_time {
                messages::info_msg(
                    format!(
                        "✅ 下载完成，耗时 {}s （{}）",
                        duration.as_secs_f64().to_string().magenta(),
                        Local::now()
                    )
                    .as_str(),
                );
            } else {
                messages::info_msg(format!("✅ 下载完成 （{}）", Local::now()).as_str());
            }
        }
        Err(e) => {
            messages::err_msg(format!("下载失败！原因：{}", e).as_str());
            let mut cause = e.source();
            let mut i = 1;
            while let Some(c) = cause {
                messages::info_msg2(format!("原因 {}: {}", i, c).as_str());
                cause = c.source();
                i += 1;
            }
            exit(1);
        }
    }
}

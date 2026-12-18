use indicatif::{ProgressBar, ProgressStyle};
use reqwest::header::{ACCEPT, USER_AGENT};
use reqwest::Client;
use std::time::Duration;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

pub async fn download_file(
    url: &str, 
    out: &str, 
    timeout: u64, 
    headers: Vec<(String, String)>, 
    useragent:&str,
    noprogress: bool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 超时拆为两段：connect_timeout 控制建连，read_timeout 是响应体传输的
    // 空闲超时（每收到一个数据块即重置），避免旧实现的"总超时"在长下载
    // 中途触发并被包装成含糊的 "error decoding response body"。
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(timeout))
        .read_timeout(Duration::from_secs(timeout))
        .build()?;

    let mut request_builder = client.get(url)
        .header(ACCEPT, "*/*");

    // 添加自定义请求头
    for (key, value) in headers {
        request_builder = request_builder.header(key, value);
    }

    request_builder = request_builder.header(USER_AGENT, useragent);

    let request = request_builder.build()?;

    let mut outfile = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(out)
        .await?;

    let mut response = client.execute(request).await?.error_for_status()?;

    let pb = if noprogress {
        ProgressBar::hidden()
    } else {
        let pb = match response.content_length() {
            Some(len) => ProgressBar::new(len),
            None => ProgressBar::no_length(),
        };
        pb.set_style(
            ProgressStyle::with_template("{spinner:.green} [{elapsed_precise}] {percent:.magenta}% |{bar:40.cyan/blue}| {bytes}/{total_bytes} (ETA {eta:.yellow}, {decimal_bytes_per_sec:.green}) 📂 {msg}")
                .expect("progress bar template should compile")
                .progress_chars("=>-"),
        );
        pb.set_message(out.to_string());
        pb
    };

    while let Some(chunk) = response.chunk().await? {
        outfile.write_all(&chunk).await?;
        pb.inc(chunk.len() as u64);
    }

    pb.set_length(pb.position());
    pb.finish_using_style();

    Ok(())
}
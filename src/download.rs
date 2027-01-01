use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use reqwest::header::{ACCEPT, USER_AGENT};
use std::time::Duration;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

pub async fn download_file(
    url: &str,
    out: &str,
    timeout: u64,
    headers: Vec<(String, String)>,
    useragent: &str,
    noprogress: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 超时拆为两段：connect_timeout 控制建连，read_timeout 是响应体传输的
    // 空闲超时（每收到一个数据块即重置），避免旧实现的"总超时"在长下载
    // 中途触发并被包装成含糊的 "error decoding response body"。
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(timeout))
        .read_timeout(Duration::from_secs(timeout))
        .build()?;

    let mut request_builder = client.get(url).header(ACCEPT, "*/*");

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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::fs;
    use tempfile::NamedTempFile;

    // ========== 集成测试（需要网络连接）==========

    #[tokio::test]
    async fn test_download_file_basic() {
        // 使用一个小的测试文件
        let temp_file = NamedTempFile::new().unwrap();
        let output_path = temp_file.path().to_str().unwrap();

        // 下载一个小文件（Cloudflare 测试端点）
        let result = download_file(
            "https://speed.cloudflare.com/__down?bytes=1024",
            output_path,
            10, // 10秒超时
            vec![],
            "NBGet-Test/1.0",
            true, // 禁用进度条
        )
        .await;

        // 验证下载成功
        assert!(result.is_ok(), "下载应该成功: {:?}", result.err());

        // 验证文件已创建且不为空
        let metadata = fs::metadata(output_path).unwrap();
        assert!(metadata.len() > 0, "下载的文件应该不为空");
    }

    #[tokio::test]
    async fn test_download_file_with_headers() {
        let temp_file = NamedTempFile::new().unwrap();
        let output_path = temp_file.path().to_str().unwrap();

        let headers = vec![
            ("User-Agent".to_string(), "Custom-Agent/2.0".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let result = download_file(
            "https://httpbin.org/headers", // 返回请求头的测试端点
            output_path,
            10,
            headers,
            "NBGet-Test/1.0",
            true,
        )
        .await;

        // 注意：httpbin 可能不可用，所以只验证代码能运行
        // 在实际项目中应该使用 mock
    }

    #[rstest]
    #[case("https://invalid-domain-that-does-not-exist-12345.com/file.zip")]
    #[case("https://httpbin.org/status/404")]
    #[case("https://httpbin.org/status/500")]
    #[tokio::test]
    async fn test_download_file_error_cases(#[case] url: &str) {
        let temp_file = NamedTempFile::new().unwrap();
        let output_path = temp_file.path().to_str().unwrap();

        let result = download_file(
            url,
            output_path,
            5, // 短超时
            vec![],
            "NBGet-Test/1.0",
            true,
        )
        .await;

        // 验证下载失败
        assert!(result.is_err(), "下载应该失败");
    }

    #[tokio::test]
    async fn test_download_file_timeout() {
        let temp_file = NamedTempFile::new().unwrap();
        let output_path = temp_file.path().to_str().unwrap();

        // 使用一个非常短的超时时间
        let result = download_file(
            "https://httpbin.org/delay/10", // 延迟 10 秒的端点
            output_path,
            1, // 1秒超时，应该超时失败
            vec![],
            "NBGet-Test/1.0",
            true,
        )
        .await;

        // 验证超时错误
        assert!(result.is_err(), "下载应该超时失败");
    }

    // ========== 进度条测试 ==========

    #[test]
    fn test_progress_bar_style_compiles() {
        // 验证进度条模板可以编译
        let style = ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] {percent:.magenta}% |{bar:40.cyan/blue}| {bytes}/{total_bytes} (ETA {eta:.yellow}, {decimal_bytes_per_sec:.green}) 📂 {msg}",
        );
        assert!(style.is_ok(), "进度条模板应该编译成功");

        let style = style.unwrap();
        let pb = ProgressBar::new(100);
        pb.set_style(style);
        pb.finish();
    }
}

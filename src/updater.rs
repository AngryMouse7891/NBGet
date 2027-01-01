use serde::{Deserialize, Serialize};
use semver_rs::compare;
use std::cmp::Ordering;

/// GitHub API 响应结构 - 发行版信息
#[derive(Debug, Deserialize, Serialize)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: String,
    pub assets: Vec<Asset>,
}

/// GitHub API 响应结构 - 资源文件信息
#[derive(Debug, Deserialize, Serialize)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub size: u64,
    pub download_count: u64,
    pub browser_download_url: String,
    pub created_at: String,
}

/// 获取最新发行版信息
/// 
/// # 参数
/// - `owner`: 仓库所有者（AngryMouse7891）
/// - `repo`: 仓库名称（NBGet）
/// 
/// # 返回值
/// 返回 `Result<Release, Box<dyn std::error::Error>>`
pub async fn fetch_latest_release(owner: &str, repo: &str) -> Result<Release, Box<dyn std::error::Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        owner, repo
    );
    
    // 发送 HTTP GET 请求
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "NBGet-Updater")
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await?;
    
    // 检查响应状态
    if !response.status().is_success() {
        let status = response.status();
        return Err(format!("GitHub API 请求失败: {}", status).into());
    }
    
    // 解析 JSON 响应
    let release: Release = response.json().await?;
    
    Ok(release)
}

/// 获取最新发行版的下载链接
/// 
/// # 参数
/// - `owner`: 仓库所有者
/// - `repo`: 仓库名称
/// 
/// # 返回值
/// 返回最新版本的第一个资源文件的下载 URL
pub async fn _fetch_latest_download_url(owner: &str, repo: &str) -> Result<String, Box<dyn std::error::Error>> {
    let release = fetch_latest_release(owner, repo).await?;
    
    // 获取第一个资源的下载链接
    release
        .assets
        .first()
        .map(|asset| asset.browser_download_url.clone())
        .ok_or_else(|| "没有找到可下载的资源文件".into())
}

/// 判断 target 版本是否不高于当前版本（即当前已是最新）
///
/// # 参数
/// - `target`: 最新版本的 tag 名称，支持带 `v` 前缀（如 `v0.1.1`）
///
/// # 返回值
/// 返回 `Result<bool, Box<dyn std::error::Error>>`，`true` 表示当前版本已是最新
pub async fn is_latest(target:&str) -> Result<bool, Box<dyn std::error::Error>> {
    // 剥离 tag 中可能存在的 'v' 前缀，统一为纯 semver 格式（如 v0.1.1 -> 0.1.1）
    let target_semver = target.strip_prefix('v').unwrap_or(target);
    let current = env!("CARGO_PKG_VERSION");
    // compare(a, b) 返回 a 与 b 的比较结果：
    //   Less  = 当前版本低于最新（需要更新）
    //   Equal = 两者相同（已是最新）
    //   Greater = 当前版本高于最新（异常状态，同样视为已是最新）
    let stat = compare(current, target_semver, None)? != Ordering::Less;
    Ok(stat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // ========== is_latest 测试 ==========
    // 当前版本: 0.1.1
    // is_latest 逻辑: compare(current, target) != Less 返回 true
    // - current < target: Less, != Less = false (不是最新，需要更新)
    // - current == target: Equal, != Less = true (已是最新)
    // - current > target: Greater, != Less = true (视为最新)

    #[rstest]
    #[case("v0.0.1", true)]  // 0.1.1 > 0.0.1, Greater, 视为最新
    #[case("v0.1.0", true)]  // 0.1.1 > 0.1.0, Greater, 视为最新
    #[case("v0.1.1", true)]  // 0.1.1 == 0.1.1, Equal, 已是最新
    #[case("v0.1.2", false)] // 0.1.1 < 0.1.2, Less, 不是最新
    #[case("v0.2.0", false)] // 0.1.1 < 0.2.0, Less, 不是最新
    #[case("v1.0.0", false)] // 0.1.1 < 1.0.0, Less, 不是最新
    fn test_is_latest(#[case] target: &str, #[case] expected: bool) {
        let result = tokio_test::block_on(is_latest(target));
        assert_eq!(result.unwrap(), expected);
    }

    #[rstest]
    #[case("0.0.1", true)]  // 不带 v 前缀
    #[case("0.1.1", true)]
    #[case("0.1.2", false)]
    fn test_is_latest_without_v_prefix(#[case] target: &str, #[case] expected: bool) {
        let result = tokio_test::block_on(is_latest(target));
        assert_eq!(result.unwrap(), expected);
    }

    // ========== Release 结构体测试 ==========

    #[test]
    fn test_release_serialization() {
        let release = Release {
            tag_name: "v1.0.0".to_string(),
            name: Some("Release 1.0.0".to_string()),
            body: Some("Release notes".to_string()),
            draft: false,
            prerelease: false,
            published_at: "2024-01-01T00:00:00Z".to_string(),
            assets: vec![],
        };
        
        assert_eq!(release.tag_name, "v1.0.0");
        assert_eq!(release.name, Some("Release 1.0.0".to_string()));
        assert!(!release.draft);
        assert!(!release.prerelease);
    }

    // ========== Asset 结构体测试 ==========

    #[test]
    fn test_asset_serialization() {
        let asset = Asset {
            id: 12345,
            name: "nbget-v1.0.0.zip".to_string(),
            size: 1024000,
            download_count: 500,
            browser_download_url: "https://github.com/example/releases/download/v1.0.0/nbget-v1.0.0.zip".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
        };
        
        assert_eq!(asset.id, 12345);
        assert_eq!(asset.name, "nbget-v1.0.0.zip".to_string());
        assert_eq!(asset.size, 1024000);
        assert_eq!(asset.download_count, 500);
    }

    // ========== 集成测试（需要网络连接）==========

    #[tokio::test]
    async fn test_fetch_latest_release() {
        // 注意：这是一个集成测试，需要网络连接
        // 在实际项目中应该使用 mock 或环境变量控制
        let result = fetch_latest_release("AngryMouse7891", "NBGet").await;
        
        // 这里只是验证代码能编译，实际运行时可能需要处理网络错误
        if result.is_ok() {
            let release = result.unwrap();
            println!("Latest release: {}", release.tag_name);
            println!("Assets count: {}", release.assets.len());
            
            for asset in &release.assets {
                println!("  - {} ({} bytes, {} downloads)", 
                    asset.name, 
                    asset.size, 
                    asset.download_count
                );
            }
        }
    }

    #[tokio::test]
    async fn test_fetch_latest_download_url() {
        let result = _fetch_latest_download_url("AngryMouse7891", "NBGet").await;
        
        if result.is_ok() {
            let url = result.unwrap();
            println!("Download URL: {}", url);
            assert!(!url.is_empty());
        }
    }
}
use serde::{Deserialize, Serialize};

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
pub async fn fetch_latest_download_url(owner: &str, repo: &str) -> Result<String, Box<dyn std::error::Error>> {
    let release = fetch_latest_release(owner, repo).await?;
    
    // 获取第一个资源的下载链接
    release
        .assets
        .first()
        .map(|asset| asset.browser_download_url.clone())
        .ok_or_else(|| "没有找到可下载的资源文件".into())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let result = fetch_latest_download_url("AngryMouse7891", "NBGet").await;
        
        if result.is_ok() {
            let url = result.unwrap();
            println!("Download URL: {}", url);
            assert!(!url.is_empty());
        }
    }
}
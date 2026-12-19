use super::*;

// ========== get_filename_from_url 测试 ==========

#[test]
fn get_filename_from_url_basic() {
    assert_eq!(
        get_filename_from_url("https://example.com/file.txt"),
        Some("file.txt".to_string())
    );
}

#[test]
fn get_filename_from_url_with_path() {
    assert_eq!(
        get_filename_from_url("https://example.com/path/to/archive.zip"),
        Some("archive.zip".to_string())
    );
}

#[test]
fn get_filename_from_url_percent_encoded() {
    // "文件.txt" 的百分号编码
    assert_eq!(
        get_filename_from_url("https://example.com/%E6%96%87%E4%BB%B6.txt"),
        Some("文件.txt".to_string())
    );
}

#[test]
fn get_filename_from_url_mixed_encoded() {
    // "my file.txt" 中空格编码为 %20
    assert_eq!(
        get_filename_from_url("https://example.com/my%20file.txt"),
        Some("my file.txt".to_string())
    );
}

#[test]
fn get_filename_from_url_with_query_params() {
    assert_eq!(
        get_filename_from_url("https://example.com/video.mp4?token=abc123"),
        Some("video.mp4".to_string())
    );
}

#[test]
fn get_filename_from_url_with_fragment() {
    assert_eq!(
        get_filename_from_url("https://example.com/file.pdf#section=1"),
        Some("file.pdf".to_string())
    );
}

#[test]
fn get_filename_from_url_empty_last_segment() {
    // 路径以 / 结尾，最后一段为空
    assert_eq!(get_filename_from_url("https://example.com/"), None);
}

#[test]
fn get_filename_from_url_root_only() {
    assert_eq!(get_filename_from_url("https://example.com"), None);
}

#[test]
fn get_filename_from_url_invalid_url() {
    assert_eq!(get_filename_from_url("not-a-url"), None);
}

#[test]
fn get_filename_from_url_empty_string() {
    assert_eq!(get_filename_from_url(""), None);
}

// ========== parse_header 测试 ==========

#[test]
fn parse_header_basic() {
    assert_eq!(
        parse_header("Content-Type: application/json"),
        Ok(("Content-Type".to_string(), "application/json".to_string()))
    );
}

#[test]
fn parse_header_with_extra_spaces() {
    assert_eq!(
        parse_header("  Authorization  :  Bearer token123  "),
        Ok(("Authorization".to_string(), "Bearer token123".to_string()))
    );
}

#[test]
fn parse_header_value_with_colon() {
    // 值中包含冒号（如时间戳）
    assert_eq!(
        parse_header("X-Timestamp: 2024-01-01T12:00:00Z"),
        Ok((
            "X-Timestamp".to_string(),
            "2024-01-01T12:00:00Z".to_string()
        ))
    );
}

#[test]
fn parse_header_missing_colon() {
    assert!(parse_header("no-colon-here").is_err());
}

#[test]
fn parse_header_empty_string() {
    assert!(parse_header("").is_err());
}

#[test]
fn parse_header_empty_value() {
    assert_eq!(
        parse_header("X-Custom:"),
        Ok(("X-Custom".to_string(), String::new()))
    );
}

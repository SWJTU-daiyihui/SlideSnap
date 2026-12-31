pub const ALLOWED_GITHUB_REPO_PREFIX: &str = "https://github.com/SWJTU-daiyihui/SlideSnap";
pub const MAX_EXTERNAL_URL_LEN: usize = 2048;

/// Strictly validates that `raw_url` points exclusively to `https://github.com/SWJTU-daiyihui/SlideSnap`
/// (e.g. Releases, `.exe` assets, or pre-filled `/issues/new` wish/bug forms), contains only
/// safe URI characters (no whitespace, quotes, backslashes, unencoded `;`, `<`, `>`, `|`, or control chars),
/// has valid `%XX` percent-encoding, and contains no path traversal (`..`).
pub fn validate_allowed_github_url(raw_url: &str) -> Result<&str, String> {
    if raw_url.is_empty() {
        return Err("链接不能为空".to_string());
    }
    if raw_url.len() > MAX_EXTERNAL_URL_LEN {
        return Err("链接长度超出安全上限 (2048)".to_string());
    }

    // Reject leading/trailing or internal whitespace & control chars immediately
    if raw_url != raw_url.trim() {
        return Err("链接不允许包含首尾空白字符".to_string());
    }

    let bytes = raw_url.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        let is_safe_uri_byte = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b':'
                    | b'/'
                    | b'?'
                    | b'#'
                    | b'['
                    | b']'
                    | b'@'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b'='
                    | b'%'
            );
        if !is_safe_uri_byte {
            return Err(format!("链接包含不允许的字符 (0x{:02X})", b));
        }
        if b == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return Err("链接包含非法的百分号编码序列".to_string());
            }
            i += 3;
            continue;
        }
        i += 1;
    }

    if !raw_url.starts_with(ALLOWED_GITHUB_REPO_PREFIX) {
        return Err("安全拦截：仅允许打开官方 GitHub 仓库 SWJTU-daiyihui/SlideSnap 链接".to_string());
    }

    // Prevent prefix-confusion attacks like `https://github.com/SWJTU-daiyihui/SlideSnapEvil`
    // or `https://github.com/SWJTU-daiyihui/SlideSnap@evil.com`
    let suffix = &raw_url[ALLOWED_GITHUB_REPO_PREFIX.len()..];
    if !suffix.is_empty() && !suffix.starts_with(['/', '?', '#']) {
        return Err("安全拦截：仓库路径边界校验未通过".to_string());
    }

    // Prevent literal or percent-encoded path traversal (`..`) escaping the repository path
    let path_part = raw_url.split(['?', '#']).next().unwrap_or(raw_url);
    let path_lower = path_part.to_ascii_lowercase();
    if path_part.contains("..")
        || path_lower.contains("%2e%2e")
        || path_lower.contains("%2e.")
        || path_lower.contains(".%2e")
    {
        return Err("安全拦截：链接路径不允许包含 `..` 越界访问".to_string());
    }

    Ok(raw_url)
}

/// Opens a validated `SWJTU-daiyihui/SlideSnap` GitHub URL in the user's default OS browser
/// without spawning a console window or invoking `cmd.exe`.
pub fn open_validated_external_url(raw_url: &str) -> Result<(), String> {
    let url = validate_allowed_github_url(raw_url)?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法调用系统浏览器打开链接: {}", e))?;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("当前环境无法启动外部浏览器: {}", e))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_slidesnap_release_exe_and_encoded_chinese_issue_urls() {
        assert!(validate_allowed_github_url("https://github.com/SWJTU-daiyihui/SlideSnap").is_ok());
        assert!(validate_allowed_github_url(
            "https://github.com/SWJTU-daiyihui/SlideSnap/releases/tag/v0.2.0"
        )
        .is_ok());
        assert!(validate_allowed_github_url(
            "https://github.com/SWJTU-daiyihui/SlideSnap/releases/download/v0.2.0/SlideSnap_Windows_x64_Portable.exe"
        )
        .is_ok());
        assert!(validate_allowed_github_url(
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?template=feature_request.yml&title=%5B%E8%AE%B8%E6%84%BF%5D%20%E5%AF%BC%E5%87%BAPPTX"
        )
        .is_ok());
    }

    #[test]
    fn rejects_non_github_hosts_wrong_owners_http_prefix_confusion_and_traversal() {
        // Non-HTTPS or other hosts
        assert!(validate_allowed_github_url("http://github.com/SWJTU-daiyihui/SlideSnap").is_err());
        assert!(validate_allowed_github_url("javascript:alert(1)").is_err());
        assert!(validate_allowed_github_url("https://evil.com/SWJTU-daiyihui/SlideSnap").is_err());

        // Wrong owner / wrong repo / prefix confusion
        assert!(validate_allowed_github_url("https://github.com/other-user/SlideSnap").is_err());
        assert!(
            validate_allowed_github_url("https://github.com/SWJTU-daiyihui/SlideSnapEvil/releases")
                .is_err()
        );
        assert!(
            validate_allowed_github_url("https://github.com/SWJTU-daiyihui/SlideSnap@evil.com")
                .is_err()
        );

        // Path traversal (literal & percent-encoded)
        assert!(validate_allowed_github_url(
            "https://github.com/SWJTU-daiyihui/SlideSnap/../OtherRepo"
        )
        .is_err());
        assert!(validate_allowed_github_url(
            "https://github.com/SWJTU-daiyihui/SlideSnap/%2e%2e/OtherRepo"
        )
        .is_err());
    }

    #[test]
    fn rejects_whitespace_quotes_semicolons_backslashes_and_control_chars() {
        for bad in [
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?title=has space",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?title=\"quoted\"",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?title='single'",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?a=1;calc.exe",
            "https://github.com/SWJTU-daiyihui/SlideSnap\\..\\cmd",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?x=<script>",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?x=a|b",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new\r\n",
            "https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?bad=%ZZ",
        ] {
            assert!(
                validate_allowed_github_url(bad).is_err(),
                "Expected unsafe URL to be rejected: {}",
                bad
            );
        }
    }
}

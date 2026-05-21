//! SSH 主机字段清洗。翻译自旧 main.js:94-122。

pub fn sanitize_label(value: &str, fallback: &str) -> String {
    let s: String = value
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    if s.is_empty() {
        fallback.to_string()
    } else {
        s
    }
}

pub fn sanitize_host_name(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(*c, '_' | '.' | ':' | '-'))
        .take(255)
        .collect()
}

pub fn sanitize_username(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(*c, '_' | '.' | '-'))
        .take(80)
        .collect()
}

/// SSH 自定义命令清洗：允许任意字符但去掉控制符且限长；要求以 `ssh` 开头
pub fn sanitize_command(value: &str) -> Result<String, String> {
    let cleaned: String = value
        .trim()
        .chars()
        .filter(|c| {
            let code = *c as u32;
            !(code <= 0x08
                || code == 0x0b
                || code == 0x0c
                || (0x0e..=0x1f).contains(&code))
        })
        .take(1000)
        .collect();
    if cleaned.is_empty() {
        return Ok(String::new());
    }
    if !cleaned.starts_with("ssh") || (cleaned.len() > 3 && !cleaned[3..].starts_with(char::is_whitespace)) {
        return Err("SSH command must start with ssh".into());
    }
    Ok(cleaned)
}

pub fn clamp_port(value: i64) -> u16 {
    value.clamp(1, 65535) as u16
}

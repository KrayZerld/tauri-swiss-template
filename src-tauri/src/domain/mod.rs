use crate::shell::error::{AppError, AppResult};

/// Example business-domain logic. Replace or expand this directory with your app's Rust engine.
pub fn echo_demo(message: &str) -> AppResult<String> {
    let trimmed = message.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("消息内容不能为空".to_string()));
    }
    Ok(format!("Rust ACK: {trimmed}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_valid_input_and_rejects_empty() {
        assert_eq!(echo_demo("  Swiss  ").expect("echo"), "Rust ACK: Swiss");
        let err = echo_demo("   ").expect_err("empty should fail");
        assert_eq!(err.code(), "INVALID_INPUT");
    }
}

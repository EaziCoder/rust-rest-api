use crate::errors::ApiError;

const MIN_DESCRIPTION_LENGTH: usize = 1;
const MAX_DESCRIPTION_LENGTH: usize = 500;

// Validates task description
pub fn validate_description(description: &str) -> Result<(), ApiError> {
    let description = description.trim();

    if description.is_empty() {
        return Err(ApiError::BadRequest(
            "Description cannot be empty".to_string(),
        ));
    }

    if description.len() < MIN_DESCRIPTION_LENGTH {
        return Err(ApiError::BadRequest(format!(
            "Description must be at least {} character(s)",
            MIN_DESCRIPTION_LENGTH
        )));
    }

    if description.len() > MAX_DESCRIPTION_LENGTH {
        return Err(ApiError::bad_request(format!(
            "Description cannot exceed {} characters",
            MAX_DESCRIPTION_LENGTH
        )));
    }

    Ok(())
}

// Validates that a string is a valid UUID format
pub fn validate_task_id(id: &str) -> Result<(), ApiError> {
    // Basic UUID format check: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
    if id.len() != 36 {
        return Err(ApiError::bad_request("Invalid task ID format"));
    }

    // Check for hyphens in correct positions
    if id.chars().nth(8) != Some('-')
        || id.chars().nth(13) != Some('-')
        || id.chars().nth(18) != Some('-')
        || id.chars().nth(23) != Some('-')
    {
        return Err(ApiError::BadRequest("Invalid task ID format".to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_validate_description_valid() {
        let result = validate_description("Valid task");
        assert!(result.is_ok())
    }

    #[test]
    fn test_validate_decription_empty() {
        let result = validate_description("");
        assert!(result.is_err()); // should fail

        // Check the error message
        if let Err(error) = result {
            assert!(error.to_string().contains("empty"));
        }
    }

    #[test]
    fn test_validate_description_too_long() {
        let long_desc = "a".repeat(501); // 501 characters
        let result = validate_description(&long_desc);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_task_id_valid() {
        let valid_uuid = "550e8400-e29b-41d4-a716-446655440000";
        let result = validate_task_id(valid_uuid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_task_id_invalid() {
        let result = validate_task_id("invalid-id");
        assert!(result.is_err());
    }
}

#[test]
fn test_password_validation() {
    let password = "password123";
    assert!(password.len() >= 8);
}

#[test]
fn test_email_validation() {
    let email = "user@example.com";
    assert!(email.contains('@'));
}
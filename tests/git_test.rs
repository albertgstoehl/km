use km::git;

#[test]
fn test_check_git_installed() {
    // Git should be installed in test environment
    let result = git::check_git_installed();
    assert!(result.is_ok());
}

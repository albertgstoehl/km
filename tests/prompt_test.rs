use km::prompt::expand_tilde;

#[test]
fn test_expand_tilde() {
    let home = dirs::home_dir().unwrap();
    let path = "~/notes";
    let expanded = expand_tilde(path);
    assert!(expanded.starts_with(home.to_str().unwrap()));
    assert!(expanded.ends_with("/notes"));
}

#[test]
fn test_expand_tilde_no_tilde() {
    let path = "/absolute/path/notes";
    let expanded = expand_tilde(path);
    assert_eq!(expanded, path);
}

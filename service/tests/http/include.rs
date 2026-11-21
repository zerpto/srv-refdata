use zerpto_refdata::http::v1::requests::regions::parse_include;

#[test]
fn include_counts_the_parent_levels() {
    assert_eq!(parse_include(None).unwrap(), 0);
    assert_eq!(parse_include(Some("parent")).unwrap(), 1);
    assert_eq!(parse_include(Some("parent.parent.parent")).unwrap(), 3);
}

#[test]
fn include_rejects_anything_else() {
    for bad in ["", "children", "parent.", "parent.child", "parent,parent"] {
        assert!(parse_include(Some(bad)).is_err(), "{bad:?}");
    }
}

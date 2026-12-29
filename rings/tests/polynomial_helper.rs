use algebraeon_rings::parsing::parse_integer_polynomial;
use algebraeon_structures::Integer;
use std::process::Command;

#[test]
#[ignore = "requires python3 to run the repository helper"]
fn script_preserves_the_degree_of_its_example() {
    let output = Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../parse_poly.py"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let rust = String::from_utf8(output.stdout).unwrap();
    let expr = rust
        .trim()
        .strip_prefix("algebraeon_rings::parsing::parse_integer_polynomial(\"")
        .and_then(|s| s.strip_suffix("\", \"x\").unwrap()"))
        .unwrap();
    let p = parse_integer_polynomial(expr, "x").unwrap();
    assert_eq!(p.degree(), Some(156));
    assert_eq!(p.coeffs().last(), Some(&Integer::ONE));
}

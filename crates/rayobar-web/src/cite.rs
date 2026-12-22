//! Validate the reference set independently from the prose. This checks bounds,
//! never whether a retrieved page actually supports the model's claims.
pub fn valid(answer: &str, count: usize) -> bool {
    let mut seen = false;
    let mut rest = answer;
    while let Some((before, tail)) = rest.split_once('[') {
        if before.contains(']') {
            return false;
        }
        let Some((n, tail)) = tail.split_once(']') else {
            return false;
        };
        if !n.bytes().all(|b| b.is_ascii_digit())
            || !n.parse::<usize>().is_ok_and(|i| (1..=count).contains(&i))
        {
            return false;
        }
        seen = true;
        rest = tail;
    }
    seen && !rest.contains(']')
}
#[test]
fn references() {
    assert!(valid("One [1][2]", 2));
    for s in ["[0]", "text", "[3]", "[1] [2", "[1][77]", "[1][a]"] {
        assert!(!valid(s, 2))
    }
}

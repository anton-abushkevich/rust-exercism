pub fn annotate(garden: &[&str]) -> Vec<String> {
    if garden.is_empty() {
        return vec![];
    }
    
    let r = garden.len();
    let c = garden[0].len();
    let mut result = Vec::with_capacity(r);
    for ri in 0..r {
        let prev = (ri > 0).then(|| garden[ri - 1].as_bytes());
        let cur  = garden[ri].as_bytes();
        let next = (ri + 1 < r).then(|| garden[ri + 1].as_bytes());

        let line: Vec<u8> = cur.iter().enumerate().map(|(ci, &ch)| {
            if ch == b'*' {
                ch
            } else {
                let n = count_neighbors([prev, Some(cur), next], ci, c);
                if n == 0 { b' ' } else { b'0' + n }
            }
        }).collect();
        result.push(String::from_utf8(line).unwrap());
    }
    result
}

fn count_neighbors(rows: [Option<&[u8]>; 3], ci: usize, width: usize) -> u8 {
    let lo = ci.saturating_sub(1);
    let hi = (ci + 1).min(width - 1);
    rows.iter()
        .filter_map(|r| *r)
        .flat_map(|row| &row[lo..=hi])
        .map(|&b| u8::from(b == b'*'))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_rows() {
        let input = &[];
        let expected: &[&str] = &[];
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn no_columns() {
        let input = &[""];
        let expected = &[""];
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn no_flowers() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "   ",
        "   ",
        "   ",
    ], &[
        "   ",
        "   ",
        "   ",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn garden_full_of_flowers() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "***",
        "***",
        "***",
    ], &[
        "***",
        "***",
        "***",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn flower_surrounded_by_spaces() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "   ",
        " * ",
        "   ",
    ], &[
        "111",
        "1*1",
        "111",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn space_surrounded_by_flowers() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "***",
        "* *",
        "***",
    ], &[
        "***",
        "*8*",
        "***",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn horizontal_line() {
        let input = &[" * * "];
        let expected = &["1*2*1"];
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn horizontal_line_flowers_at_edges() {
        let input = &["*   *"];
        let expected = &["*1 1*"];
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn vertical_line() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        " ",
        "*",
        " ",
        "*",
        " ",
    ], &[
        "1",
        "*",
        "2",
        "*",
        "1",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn vertical_line_flowers_at_edges() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "*",
        " ",
        " ",
        " ",
        "*",
    ], &[
        "*",
        "1",
        " ",
        "1",
        "*",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn cross() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        "  *  ",
        "  *  ",
        "*****",
        "  *  ",
        "  *  ",
    ], &[
        " 2*2 ",
        "25*52",
        "*****",
        "25*52",
        " 2*2 ",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn large_garden() {
        #[rustfmt::skip]
    let (input, expected) = (&[
        " *  * ",
        "  *   ",
        "    * ",
        "   * *",
        " *  * ",
        "      ",
    ], &[
        "1*22*1",
        "12*322",
        " 123*2",
        "112*4*",
        "1*22*2",
        "111111",
    ]);
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
    #[test]
    fn multiple_adjacent_flowers() {
        let input = &[" ** "];
        let expected = &["1**1"];
        let actual = annotate(input);
        assert_eq!(actual, expected);
    }
}
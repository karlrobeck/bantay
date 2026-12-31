//! Matching compiled path patterns against normalized repository paths.

use std::collections::BTreeSet;

use crate::features::path_pattern::Bindings;
use crate::features::path_pattern::syntax::{Atom, Segment};

pub(super) fn match_path(
    segments: &[Segment],
    capture_names: &BTreeSet<String>,
    path: &str,
    scope: &Bindings,
) -> Option<Bindings> {
    let path_segments = split_normalized_path(path)?;
    let initial: Bindings = scope
        .iter()
        .filter(|(name, _)| capture_names.contains(name.as_str()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    match_segments(segments, &path_segments, &initial)
}

fn split_normalized_path(path: &str) -> Option<Vec<&str>> {
    if path.is_empty() || path.starts_with('/') || path.ends_with('/') {
        return None;
    }
    let segments: Vec<&str> = path.split('/').collect();
    if segments
        .iter()
        .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
    {
        return None;
    }
    Some(segments)
}

fn match_segments(pattern: &[Segment], path: &[&str], bindings: &Bindings) -> Option<Bindings> {
    let Some((first, rest)) = pattern.split_first() else {
        return if path.is_empty() {
            Some(bindings.clone())
        } else {
            None
        };
    };
    match first {
        Segment::DoubleStar => {
            // Greedy: try consuming as many path segments as possible first.
            for consumed in (0..=path.len()).rev() {
                if let Some(result) = match_segments(rest, &path[consumed..], bindings) {
                    return Some(result);
                }
            }
            None
        }
        Segment::Atoms(atoms) => {
            let (segment, remaining) = path.split_first()?;
            let chars: Vec<char> = segment.chars().collect();
            match_atoms(atoms, &chars, 0, rest, remaining, bindings)
        }
    }
}

fn match_atoms(
    atoms: &[Atom],
    chars: &[char],
    char_index: usize,
    rest_segments: &[Segment],
    rest_path: &[&str],
    bindings: &Bindings,
) -> Option<Bindings> {
    let Some((atom, rest_atoms)) = atoms.split_first() else {
        return if char_index == chars.len() {
            match_segments(rest_segments, rest_path, bindings)
        } else {
            None
        };
    };
    match atom {
        Atom::Literal(expected) => {
            if chars.get(char_index) == Some(expected) {
                match_atoms(
                    rest_atoms,
                    chars,
                    char_index + 1,
                    rest_segments,
                    rest_path,
                    bindings,
                )
            } else {
                None
            }
        }
        Atom::Question => {
            if char_index < chars.len() && chars[char_index] != '/' {
                match_atoms(
                    rest_atoms,
                    chars,
                    char_index + 1,
                    rest_segments,
                    rest_path,
                    bindings,
                )
            } else {
                None
            }
        }
        Atom::Star => {
            // Greedy: try consuming as many characters as possible first.
            for next in (char_index..=chars.len()).rev() {
                if let Some(result) =
                    match_atoms(rest_atoms, chars, next, rest_segments, rest_path, bindings)
                {
                    return Some(result);
                }
            }
            None
        }
        Atom::Alternation(alternatives) => {
            for alternative in alternatives {
                let alternative_chars: Vec<char> = alternative.chars().collect();
                if chars[char_index..].starts_with(&alternative_chars) {
                    if let Some(result) = match_atoms(
                        rest_atoms,
                        chars,
                        char_index + alternative_chars.len(),
                        rest_segments,
                        rest_path,
                        bindings,
                    ) {
                        return Some(result);
                    }
                }
            }
            None
        }
        Atom::Capture(name) => match_capture(
            rest_atoms,
            chars,
            char_index,
            name,
            rest_segments,
            rest_path,
            bindings,
        ),
    }
}

fn match_capture(
    rest_atoms: &[Atom],
    chars: &[char],
    char_index: usize,
    name: &str,
    rest_segments: &[Segment],
    rest_path: &[&str],
    bindings: &Bindings,
) -> Option<Bindings> {
    if let Some(bound) = bindings.get(name) {
        let bound_chars: Vec<char> = bound.chars().collect();
        if bound_chars.is_empty() || bound_chars.iter().any(|ch| matches!(ch, '/' | '.')) {
            return None;
        }
        if chars[char_index..].starts_with(&bound_chars) {
            return match_atoms(
                rest_atoms,
                chars,
                char_index + bound_chars.len(),
                rest_segments,
                rest_path,
                bindings,
            );
        }
        return None;
    }
    let mut end = char_index;
    while end < chars.len() && !matches!(chars[end], '/' | '.') {
        end += 1;
    }
    // Greedy: try the longest capture first, then backtrack to shorter values.
    for next in (char_index + 1..=end).rev() {
        let value: String = chars[char_index..next].iter().collect();
        let mut extended = bindings.clone();
        extended.insert(name.to_owned(), value);
        if let Some(result) =
            match_atoms(rest_atoms, chars, next, rest_segments, rest_path, &extended)
        {
            return Some(result);
        }
    }
    None
}

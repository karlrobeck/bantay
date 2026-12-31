//! Matching compiled path patterns against normalized repository paths.

use std::collections::BTreeSet;

use crate::features::path_pattern::Bindings;
use crate::features::path_pattern::syntax::{Atom, Segment};

pub fn match_path(segments: &[Segment], path: &str, scope: &Bindings) -> Option<Bindings> {
    let path_segments = split_normalized_path(path)?;
    let names = capture_names(segments);
    let initial: Bindings = scope
        .iter()
        .filter(|(name, _)| names.contains(name.as_str()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    match_segments(segments, &path_segments, initial)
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

fn capture_names(segments: &[Segment]) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    for segment in segments {
        if let Segment::Atoms(atoms) = segment {
            for atom in atoms {
                if let Atom::Capture(name) = atom {
                    names.insert(name.as_str());
                }
            }
        }
    }
    names
}

fn match_segments(pattern: &[Segment], path: &[&str], bindings: Bindings) -> Option<Bindings> {
    let Some((first, rest)) = pattern.split_first() else {
        return path.is_empty().then_some(bindings);
    };
    match first {
        Segment::DoubleStar => {
            // Greedy: try consuming as many path segments as possible first.
            for consumed in (0..=path.len()).rev() {
                if let Some(result) = match_segments(rest, &path[consumed..], bindings.clone()) {
                    return Some(result);
                }
            }
            None
        }
        Segment::Atoms(atoms) => {
            let (segment, remaining) = path.split_first()?;
            let bindings = match_atoms(atoms, segment, &bindings)?;
            match_segments(rest, remaining, bindings)
        }
    }
}

fn match_atoms(atoms: &[Atom], segment: &str, bindings: &Bindings) -> Option<Bindings> {
    let chars: Vec<char> = segment.chars().collect();
    match_atoms_from(atoms, &chars, 0, bindings)
}

fn match_atoms_from(
    atoms: &[Atom],
    chars: &[char],
    char_index: usize,
    bindings: &Bindings,
) -> Option<Bindings> {
    let Some((atom, rest)) = atoms.split_first() else {
        return (char_index == chars.len()).then(|| bindings.clone());
    };
    match atom {
        Atom::Literal(expected) => {
            if chars.get(char_index) == Some(expected) {
                match_atoms_from(rest, chars, char_index + 1, bindings)
            } else {
                None
            }
        }
        Atom::Question => {
            if char_index < chars.len() && chars[char_index] != '/' {
                match_atoms_from(rest, chars, char_index + 1, bindings)
            } else {
                None
            }
        }
        Atom::Star => {
            // Greedy: try consuming as many characters as possible first.
            for next in (char_index..=chars.len()).rev() {
                if let Some(result) = match_atoms_from(rest, chars, next, bindings) {
                    return Some(result);
                }
            }
            None
        }
        Atom::Alternation(alternatives) => {
            for alternative in alternatives {
                let alternative_chars: Vec<char> = alternative.chars().collect();
                if chars[char_index..].starts_with(&alternative_chars) {
                    if let Some(result) = match_atoms_from(
                        rest,
                        chars,
                        char_index + alternative_chars.len(),
                        bindings,
                    ) {
                        return Some(result);
                    }
                }
            }
            None
        }
        Atom::Capture(name) => match_capture(rest, chars, char_index, name, bindings),
    }
}

fn match_capture(
    rest: &[Atom],
    chars: &[char],
    char_index: usize,
    name: &str,
    bindings: &Bindings,
) -> Option<Bindings> {
    if let Some(bound) = bindings.get(name) {
        let bound_chars: Vec<char> = bound.chars().collect();
        if bound_chars.is_empty() || bound_chars.iter().any(|ch| matches!(ch, '/' | '.')) {
            return None;
        }
        if chars[char_index..].starts_with(&bound_chars) {
            return match_atoms_from(rest, chars, char_index + bound_chars.len(), bindings);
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
        if let Some(result) = match_atoms_from(rest, chars, next, &extended) {
            return Some(result);
        }
    }
    None
}

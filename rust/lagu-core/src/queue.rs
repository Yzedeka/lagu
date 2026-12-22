//! Queue state transitions.
//!
//! Pure list/state logic for playing a context, adding, removing, moving and
//! shuffling queue entries. The React hook only stores the returned state.

use crate::json::{json_string_array};
use crate::json_parse::{self, Json};
use std::collections::HashMap;

struct QueueState {
    order: Vec<String>,
    index: i64,
    original: Option<Vec<String>>,
}

impl QueueState {
    fn from_json(root: &Json) -> Self {
        let order = root
            .get("order")
            .and_then(|value| value.as_arr())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        let index = root.i64_of("index").unwrap_or(-1);
        let original = root
            .get("original")
            .and_then(|value| value.as_arr())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str())
                    .map(String::from)
                    .collect()
            });
        QueueState {
            order,
            index,
            original,
        }
    }

    fn to_json(&self) -> String {
        let mut out = format!(
            "{{\"order\":{},\"index\":{}",
            json_string_array(&self.order),
            self.index
        );
        if let Some(original) = &self.original {
            out.push_str(&format!(
                ",\"original\":{}",
                json_string_array(original)
            ));
        }
        out.push('}');
        out
    }
}

fn shuffle_list(items: &mut [String], seed: u32) {
    let mut state: u64 = if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed as u64
    };
    if items.len() > 1 {
        for i in (1..items.len()).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let j = (state % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
}

fn unshuffle(order: &[String], original: &[String]) -> Vec<String> {
    let mut remaining: HashMap<&str, usize> = HashMap::new();
    for id in order {
        *remaining.entry(id.as_str()).or_insert(0) += 1;
    }
    let mut restored: Vec<String> = Vec::with_capacity(order.len());
    for id in original {
        if let Some(count) = remaining.get_mut(id.as_str()) {
            if *count > 0 {
                restored.push(id.clone());
                *count -= 1;
            }
        }
    }
    for id in order {
        if let Some(count) = remaining.get_mut(id.as_str()) {
            if *count > 0 {
                restored.push(id.clone());
                *count -= 1;
            }
        }
    }
    restored
}

fn current_id(state: &QueueState) -> Option<String> {
    if state.index >= 0 && (state.index as usize) < state.order.len() {
        Some(state.order[state.index as usize].clone())
    } else {
        None
    }
}

/// Apply a queue operation described by JSON input.
///
/// `op`: `play_context`, `play_track`, `play_next`, `add`, `remove`, `move` or
/// `toggle_shuffle`. Returns the resulting queue state as JSON.
pub fn apply_json(input: &str) -> String {
    let Some(root) = json_parse::parse(input) else {
        return "{\"order\":[],\"index\":-1}".to_string();
    };
    let mut state = QueueState::from_json(&root);
    let op = root.str_of("op").unwrap_or("");
    let seed = root.i64_of("seed").unwrap_or(0) as u32;

    match op {
        "play_context" => {
            if state.order.is_empty() {
                state.index = -1;
                state.original = None;
                return state.to_json();
            }
            let last = state.order.len() as i64 - 1;
            let index = state.index.clamp(0, last) as usize;
            let shuffle = matches!(root.get("shuffle"), Some(Json::Bool(true)));
            if shuffle {
                let ids = state.order.clone();
                let selected = ids[index].clone();
                let mut rest: Vec<String> = ids
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != index)
                    .map(|(_, id)| id.clone())
                    .collect();
                shuffle_list(&mut rest, seed);
                let mut order = Vec::with_capacity(ids.len());
                order.push(selected);
                order.extend(rest);
                state.order = order;
                state.index = 0;
                state.original = Some(ids);
            } else {
                state.index = index as i64;
                state.original = None;
            }
        }
        "play_track" => {
            let track_id = root.str_of("trackId").unwrap_or("").to_string();
            if let Some(pos) = state.order.iter().position(|id| *id == track_id) {
                state.index = pos as i64;
            } else {
                let len = state.order.len() as i64;
                state.order.push(track_id);
                state.index = len;
            }
        }
        "play_next" => {
            let track_id = root.str_of("trackId").unwrap_or("").to_string();
            if state.order.is_empty() {
                state.order.push(track_id);
                state.index = 0;
                state.original = None;
            } else {
                let at = if state.index < 0 {
                    state.order.len()
                } else {
                    ((state.index + 1) as usize).min(state.order.len())
                };
                state.order.insert(at, track_id);
            }
        }
        "add" => {
            let track_id = root.str_of("trackId").unwrap_or("").to_string();
            if state.order.is_empty() {
                state.order.push(track_id);
                state.index = 0;
                state.original = None;
            } else {
                state.order.push(track_id);
            }
        }
        "remove" => {
            let remove_index = root.i64_of("removeIndex").unwrap_or(-1);
            let len = state.order.len() as i64;
            if remove_index < 0 || remove_index >= len {
                return state.to_json();
            }
            state.order.remove(remove_index as usize);
            if remove_index < state.index {
                state.index -= 1;
            } else if remove_index == state.index {
                state.index = if state.order.is_empty() {
                    -1
                } else {
                    state.index.min(state.order.len() as i64 - 1)
                };
            }
        }
        "move" => {
            let from = root.i64_of("from").unwrap_or(-1);
            let to = root.i64_of("to").unwrap_or(-1);
            if from == to {
                return state.to_json();
            }
            let len = state.order.len() as i64;
            if from >= 0 && to >= 0 && from < len && to < len {
                let current = current_id(&state);
                let item = state.order.remove(from as usize);
                state.order.insert(to as usize, item);
                if let Some(current) = current {
                    if let Some(pos) = state.order.iter().position(|id| *id == current) {
                        state.index = pos as i64;
                    }
                }
            }
        }
        "toggle_shuffle" => {
            let next_shuffle = matches!(root.get("nextShuffle"), Some(Json::Bool(true)));
            if next_shuffle {
                let Some(current) = current_id(&state) else {
                    return state.to_json();
                };
                let index = state.index as usize;
                let mut rest: Vec<String> = state
                    .order
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != index)
                    .map(|(_, id)| id.clone())
                    .collect();
                shuffle_list(&mut rest, seed);
                let original = state.order.clone();
                let mut order = Vec::with_capacity(rest.len() + 1);
                order.push(current);
                order.extend(rest);
                state.order = order;
                state.index = 0;
                state.original = Some(original);
            } else {
                let Some(original) = state.original.clone() else {
                    return state.to_json();
                };
                let current = current_id(&state);
                let order = unshuffle(&state.order, &original);
                let index = current
                    .and_then(|id| order.iter().position(|entry| *entry == id).map(|pos| pos as i64))
                    .unwrap_or(state.index);
                state.order = order;
                state.index = index;
                state.original = None;
            }
        }
        _ => {}
    }

    state.to_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_and_adjusts_current_index() {
        let out = apply_json(r#"{"op":"remove","order":["a","b","c"],"index":2,"removeIndex":1}"#);
        assert_eq!(out, r#"{"order":["a","c"],"index":1}"#);
        let out = apply_json(r#"{"op":"remove","order":["a","b"],"index":1,"removeIndex":1}"#);
        assert_eq!(out, r#"{"order":["a"],"index":0}"#);
    }

    #[test]
    fn play_context_shuffle_keeps_selected_first_and_original() {
        let out = apply_json(r#"{"op":"play_context","order":["a","b","c"],"index":1,"shuffle":true,"seed":7}"#);
        assert!(out.contains("\"index\":0"));
        assert!(out.contains("\"original\":[\"a\",\"b\",\"c\"]"));
        assert!(out.starts_with("{\"order\":[\"b\","));
    }
}

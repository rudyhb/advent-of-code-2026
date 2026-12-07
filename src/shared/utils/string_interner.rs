#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Symbol(usize);

#[derive(Default)]
pub struct StringInterner<'a> {
    ids: HashMap<&'a str, Symbol>,
    strings: Vec<&'a str>,
}

impl<'a> StringInterner<'a> {
    pub fn intern(&mut self, s: &'a str) -> Symbol {
        *self.ids.entry(s).or_insert_with(|| {
            let id = self.strings.len();
            self.strings.push(s);
            Symbol(id)
        })
    }

    pub fn get_symbol(&self, s: &'a str) -> Option<Symbol> {
        self.ids.get(s).copied()
    }

    #[inline]
    pub fn resolve(&self, id: Symbol) -> &'a str {
        self.strings[id.0]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.strings.len()
    }
}

impl Symbol {
    #[inline]
    pub const fn as_usize(&self) -> usize {
        self.0
    }
    pub fn from_raw(value: usize) -> Self {
        Self(value)
    }
}

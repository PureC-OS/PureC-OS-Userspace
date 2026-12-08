use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use gfx::Mask;

pub struct IconCache {
    dir: String,
    map: BTreeMap<String, Option<Mask>>,
}

impl IconCache {
    pub fn new(dir: &str) -> IconCache {
        IconCache { dir: dir.into(), map: BTreeMap::new() }
    }

    pub fn get(&mut self, name: &str) -> Option<&Mask> {
        if name.is_empty() || name.contains('/') {
            return None;
        }
        if !self.map.contains_key(name) {
            let path = format!("{}/{}.icn", self.dir, name);
            let mask = purec::fs::read_file(&path).and_then(|b| Mask::from_icn(&b));
            self.map.insert(name.into(), mask);
        }
        self.map.get(name).and_then(|m| m.as_ref())
    }

    pub fn has(&mut self, name: &str) -> bool {
        self.get(name).is_some()
    }
}

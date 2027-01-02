use super::*;
use matroska::Matroska;

#[derive(Default)]
pub struct CacheMatroska(FxHashMap<ArcPathBuf, Option<Matroska>>);

impl CacheMatroska {
    pub fn get(&mut self, src: &ArcPathBuf) -> Option<&Matroska> {
        if !self.0.contains_key(src) {
            let v = matroska::open(src).ok();
            self.0.insert(src.clone(), v);
        }
        self.immut(src)
    }

    pub fn immut(&self, src: &Path) -> Option<&Matroska> {
        self.0.get(src).and_then(|v| v.as_ref())
    }
}

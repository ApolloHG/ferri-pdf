//! Successful embedding checks shared by renders of the same variable font.
use super::{FontError, VariationKey};
use crate::work::{self, Work};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

const MAX_CACHED_FONT_BYTES: usize = 64 << 20;
const MAX_CACHED_FACES: usize = 32;
const MAX_INSTANCES_PER_FACE: usize = 64;

type InstanceCheck = Arc<OnceLock<Result<(), subsetter::Error>>>;

pub(super) struct ValidatedFace {
    pub(super) data: Arc<Vec<u8>>,
    index: u32,
    instances: Mutex<Vec<(VariationKey, InstanceCheck)>>,
}

/// Keep recently used entries at the front of each bounded cache.
fn promote<T>(entries: &mut [T], matches: impl Fn(&T) -> bool) -> Option<&T> {
    let index = entries.iter().position(matches)?;
    entries[..=index].rotate_right(1);
    entries.first()
}

impl ValidatedFace {
    fn new(data: Arc<Vec<u8>>, index: u32) -> Arc<Self> {
        Arc::new(Self {
            data,
            index,
            instances: Mutex::default(),
        })
    }

    pub(super) fn bundled(data: &[u8]) -> Arc<Self> {
        Self::new(Arc::new(data.to_vec()), 0)
    }

    /// Check the source before matching it (CSS Fonts 4 §4.3). Neither a URL nor a
    /// document's font ID identifies the bytes a later render will receive.
    pub(super) fn load(data: Arc<Vec<u8>>, index: u32) -> Result<Arc<Self>, FontError> {
        static FACES: Mutex<Vec<Arc<ValidatedFace>>> = Mutex::new(Vec::new());
        let face = ttf_parser::Face::parse(&data, index).map_err(FontError::InvalidFont)?;
        let cacheable = face.is_variable() && data.capacity() <= MAX_CACHED_FONT_BYTES;
        let matches = |f: &Arc<Self>| f.index == index && f.data == data;
        if cacheable {
            let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(hit) = promote(&mut faces, matches) {
                return Ok(hit.clone());
            }
        }
        embed_all_glyphs(&data, index, &face, &[]).map_err(FontError::Unembeddable)?;
        if !cacheable {
            return Ok(Self::new(data, index));
        }
        let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
        // Another render may have validated this face while we were subsetting it.
        if let Some(hit) = promote(&mut faces, matches) {
            return Ok(hit.clone());
        }
        let validated = Self::new(data, index);
        faces.insert(0, validated.clone());
        faces.truncate(MAX_CACHED_FACES);
        let mut bytes = 0;
        if let Some(limit) = faces.iter().position(|f| {
            bytes += f.data.capacity();
            bytes > MAX_CACHED_FONT_BYTES
        }) {
            faces.truncate(limit);
        }
        Ok(validated)
    }

    pub(super) fn check_instance(
        &self,
        face: &ttf_parser::Face<'_>,
        key: &VariationKey,
    ) -> Result<(), subsetter::Error> {
        // Only exports checking the same coordinates wait for each other.
        let check = {
            let mut instances = self
                .instances
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if let Some((_, check)) = promote(&mut instances, |(saved, _)| saved == key) {
                check.clone()
            } else {
                let check = InstanceCheck::default();
                instances.insert(0, (key.clone(), check.clone()));
                instances.truncate(MAX_INSTANCES_PER_FACE);
                check
            }
        };
        let result = *check.get_or_init(|| embed_all_glyphs(&self.data, self.index, face, key));
        if result.is_err() {
            self.instances
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .retain(|(_, saved)| !Arc::ptr_eq(saved, &check));
        }
        result
    }
}

/// Check every glyph with the same subsetter the PDF writer uses for the final subset.
fn embed_all_glyphs(
    data: &[u8],
    index: u32,
    face: &ttf_parser::Face<'_>,
    variations: &[([u8; 4], u32)],
) -> Result<(), subsetter::Error> {
    work::count(Work::FontEmbeddingCheck, 1);
    let glyphs: Vec<u16> = (0..face.number_of_glyphs()).collect();
    let coordinates: Vec<_> = variations
        .iter()
        .map(|(tag, value)| (subsetter::Tag::new(tag), f32::from_bits(*value)))
        .collect();
    subsetter::subset_with_variations(
        data,
        index,
        &coordinates,
        &subsetter::GlyphRemapper::new_from_glyphs_sorted(&glyphs),
    )
    .map(|_| ())
}

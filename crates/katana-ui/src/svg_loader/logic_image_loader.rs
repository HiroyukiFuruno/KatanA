use super::types::*;
use std::sync::{Arc, atomic::AtomicU64, atomic::Ordering::Relaxed};

use egui::{
    Context,
    load::{BytesPoll, ImageLoadResult, ImageLoader, ImagePoll, LoadError, SizeHint},
};

impl ImageLoader for KatanaSvgLoader {
    fn id(&self) -> &str {
        Self::ID
    }

    fn load(&self, ctx: &Context, uri: &str, size_hint: SizeHint) -> ImageLoadResult {
        if !Self::is_supported(uri) {
            return Err(LoadError::NotSupported);
        }

        let mut cache = self.cache.lock();
        let bucket = bucket_for(&mut cache, uri);
        if let Some(entry) = bucket.entries.iter().find(|e| e.size_hint == size_hint) {
            entry
                .data
                .last_used
                .store(self.pass_index.load(Relaxed), Relaxed);
            return entry
                .data
                .result
                .clone()
                .map(|image| ImagePoll::Ready { image })
                .map_err(|_| LoadError::NotSupported);
        }
        self.load_uncached(ctx, bucket, size_hint)
    }

    fn forget(&self, uri: &str) {
        self.cache.lock().retain(|bucket| bucket.uri != uri);
    }

    fn forget_all(&self) {
        self.cache.lock().clear();
    }

    fn byte_size(&self) -> usize {
        self.cache
            .lock()
            .iter()
            .flat_map(|bucket| bucket.entries.iter())
            .map(|entry| match &entry.data.result {
                Ok(image) => std::mem::size_of_val(image.pixels()),
                Err(err) => err.len(),
            })
            .sum()
    }

    fn end_pass(&self, pass_index: u64) {
        self.pass_index.store(pass_index, Relaxed);
        let mut cache = self.cache.lock();
        cache.retain_mut(|bucket| {
            if 2 <= bucket.entries.len() {
                bucket
                    .entries
                    .retain(|entry| pass_index <= entry.data.last_used.load(Relaxed) + 1);
            }
            !bucket.entries.is_empty()
        });
    }
}

fn bucket_for<'a>(cache: &'a mut Vec<SvgCacheBucket>, uri: &str) -> &'a mut SvgCacheBucket {
    let index = cache
        .iter()
        .position(|bucket| bucket.uri == uri)
        .unwrap_or_else(|| {
            cache.push(SvgCacheBucket {
                uri: uri.to_owned(),
                entries: Vec::new(),
            });
            cache.len() - 1
        });
    &mut cache[index]
}

impl KatanaSvgLoader {
    fn load_uncached(
        &self,
        ctx: &Context,
        bucket: &mut SvgCacheBucket,
        size_hint: SizeHint,
    ) -> ImageLoadResult {
        let result = match load_bytes_from_uri(ctx, &bucket.uri) {
            Ok(BytesPoll::Pending { size }) => return Ok(ImagePoll::Pending { size }),
            Ok(BytesPoll::Ready { bytes, .. }) => Self::preprocess_svg_bytes(&bytes)
                .and_then(|svg| {
                    Self::rasterize_svg_bytes_with_size(svg.as_bytes(), size_hint, &self.options)
                })
                .map(Arc::new),
            Err(err) => {
                self.store_result(bucket, size_hint, Err(err.to_string()));
                return Err(err);
            }
        };
        self.store_result(bucket, size_hint, result.clone());
        result
            .map(|image| ImagePoll::Ready { image })
            .map_err(|error| {
                tracing::warn!("SVG rasterization failed for {}: {error}", bucket.uri);
                LoadError::NotSupported
            })
    }

    fn store_result(
        &self,
        bucket: &mut SvgCacheBucket,
        size_hint: SizeHint,
        result: Result<Arc<egui::ColorImage>, String>,
    ) {
        bucket.entries.push(SvgCacheEntry {
            size_hint,
            data: Entry {
                last_used: AtomicU64::new(self.pass_index.load(Relaxed)),
                result,
            },
        });
    }
}

fn parse_data_uri_body(meta: &str, content: &str) -> Result<BytesPoll, LoadError> {
    let bytes = if meta.ends_with(";base64") {
        use base64::{Engine as _, engine::general_purpose};
        general_purpose::STANDARD
            .decode(content.trim())
            .map_err(|err| LoadError::Loading(format!("Base64 decode error: {err}")))?
    } else {
        decode_svg_text(content)
    };
    Ok(BytesPoll::Ready {
        size: None,
        bytes: egui::load::Bytes::Shared(Arc::from(bytes)),
        mime: None,
    })
}

fn decode_svg_text(content: &str) -> Vec<u8> {
    let bytes = content.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..=i + 2])
            && let Ok(byte) = u8::from_str_radix(hex, HEX_RADIX)
        {
            decoded.push(byte);
            i += PERCENT_ENCODE_LEN;
            continue;
        }
        decoded.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned().into_bytes()
}

fn load_bytes_from_uri(ctx: &Context, uri: &str) -> Result<BytesPoll, egui::load::LoadError> {
    let Some(data) = uri.strip_prefix("data:") else {
        return ctx.try_load_bytes(uri);
    };
    let Some((meta, content)) = data.split_once(',') else {
        return Err(egui::load::LoadError::Loading(
            "Invalid data URI format".into(),
        ));
    };
    parse_data_uri_body(meta, content)
}

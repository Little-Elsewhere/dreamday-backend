use image::imageops::FilterType;

use crate::features::trips::constants::COVER_MAX_WIDTH;
use crate::features::trips::error::TripError;
use crate::shared::image::{decode_upload, encode_webp};

pub(crate) fn render_cover(bytes: &[u8]) -> Result<Vec<u8>, TripError> {
    let image = decode_upload(bytes).map_err(|_| TripError::UnsupportedImage)?;
    if image.width() <= COVER_MAX_WIDTH {
        return Ok(encode_webp(&image));
    }
    let height = scaled_height(image.width(), image.height());
    let resized = image.resize_exact(COVER_MAX_WIDTH, height, FilterType::Lanczos3);
    Ok(encode_webp(&resized))
}

fn scaled_height(width: u32, height: u32) -> u32 {
    let scaled =
        (u64::from(height) * u64::from(COVER_MAX_WIDTH) + u64::from(width) / 2) / u64::from(width);
    u32::try_from(scaled.max(1)).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_keeps_the_ratio_rounded_to_the_nearest_pixel() {
        assert_eq!(scaled_height(3000, 2000), 1067);
        assert_eq!(scaled_height(3200, 1800), 900);
        assert_eq!(scaled_height(9000, 2), 1);
    }

    #[test]
    fn a_text_file_is_unsupported() {
        assert!(matches!(
            render_cover(b"hello"),
            Err(TripError::UnsupportedImage)
        ));
    }
}

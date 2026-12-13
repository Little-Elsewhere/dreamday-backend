use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

use crate::features::profile::constants::{
    AVATAR_SIDE, AVATAR_WEBP_QUALITY, MAX_AVATAR_DECODE_BYTES, MAX_AVATAR_SOURCE_SIDE,
};
use crate::features::profile::error::ProfileError;

pub(crate) fn render_avatar(bytes: &[u8]) -> Result<Vec<u8>, ProfileError> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ProfileError::UnsupportedImage)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
    ) {
        return Err(ProfileError::UnsupportedImage);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_AVATAR_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_AVATAR_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_AVATAR_DECODE_BYTES);
    reader.limits(limits);

    let mut decoder = reader
        .into_decoder()
        .map_err(|_| ProfileError::UnsupportedImage)?;
    let orientation = decoder
        .orientation()
        .map_err(|_| ProfileError::UnsupportedImage)?;
    let mut image =
        DynamicImage::from_decoder(decoder).map_err(|_| ProfileError::UnsupportedImage)?;
    image.apply_orientation(orientation);

    let side = image.width().min(image.height());
    let square = image
        .crop_imm(
            (image.width() - side) / 2,
            (image.height() - side) / 2,
            side,
            side,
        )
        .resize_exact(AVATAR_SIDE, AVATAR_SIDE, FilterType::Lanczos3)
        .to_rgba8();
    let encoded = webp::Encoder::from_rgba(square.as_raw(), AVATAR_SIDE, AVATAR_SIDE)
        .encode(AVATAR_WEBP_QUALITY);
    Ok(encoded.to_vec())
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};

    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        RgbImage::from_pixel(width, height, Rgb([10, 120, 80]))
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        bytes
    }

    #[test]
    fn a_small_portrait_is_scaled_up_to_a_square_webp() {
        let avatar = render_avatar(&png(100, 300)).unwrap();

        assert_eq!(image::guess_format(&avatar).unwrap(), ImageFormat::WebP);
        let decoded = image::load_from_memory(&avatar).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (512, 512));
    }

    #[test]
    fn text_and_truncated_images_are_unsupported() {
        let truncated = &png(50, 50)[..40];
        for bytes in [
            b"hello world".as_slice(),
            truncated,
            b"GIF89a\x01\x00\x01\x00",
        ] {
            assert!(matches!(
                render_avatar(bytes),
                Err(ProfileError::UnsupportedImage)
            ));
        }
    }

    #[test]
    fn an_image_beyond_the_size_limit_is_unsupported() {
        let mut header = png(1, 1);
        header[16..20].copy_from_slice(&20_000_u32.to_be_bytes());
        header[20..24].copy_from_slice(&20_000_u32.to_be_bytes());

        assert!(matches!(
            render_avatar(&header),
            Err(ProfileError::UnsupportedImage)
        ));
    }
}

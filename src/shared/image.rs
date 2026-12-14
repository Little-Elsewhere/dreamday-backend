use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

pub(crate) const MAX_IMAGE_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

const MAX_SOURCE_SIDE: u32 = 10_000;
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;
const WEBP_QUALITY: f32 = 82.0;

#[derive(Debug, thiserror::Error)]
#[error("the upload is not a JPEG, PNG or WebP image")]
pub(crate) struct UnsupportedImage;

pub(crate) fn decode_upload(bytes: &[u8]) -> Result<DynamicImage, UnsupportedImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| UnsupportedImage)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
    ) {
        return Err(UnsupportedImage);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);

    let mut decoder = reader.into_decoder().map_err(|_| UnsupportedImage)?;
    let orientation = decoder.orientation().map_err(|_| UnsupportedImage)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| UnsupportedImage)?;
    image.apply_orientation(orientation);
    Ok(image)
}

pub(crate) fn encode_webp(image: &DynamicImage) -> Vec<u8> {
    let rgba = image.to_rgba8();
    webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
        .encode(WEBP_QUALITY)
        .to_vec()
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
    fn a_png_is_decoded_and_encoded_as_webp() {
        let image = decode_upload(&png(30, 20)).unwrap();
        let webp = encode_webp(&image);

        assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);
        let decoded = image::load_from_memory(&webp).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (30, 20));
    }

    #[test]
    fn text_truncated_and_gif_uploads_are_unsupported() {
        let truncated = &png(50, 50)[..40];
        for bytes in [
            b"hello world".as_slice(),
            truncated,
            b"GIF89a\x01\x00\x01\x00",
        ] {
            assert!(decode_upload(bytes).is_err());
        }
    }

    #[test]
    fn an_image_beyond_the_size_limit_is_unsupported() {
        let mut header = png(1, 1);
        header[16..20].copy_from_slice(&20_000_u32.to_be_bytes());
        header[20..24].copy_from_slice(&20_000_u32.to_be_bytes());

        assert!(decode_upload(&header).is_err());
    }
}

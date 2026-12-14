use image::imageops::FilterType;

use crate::features::profile::constants::AVATAR_SIDE;
use crate::features::profile::error::ProfileError;
use crate::shared::image::{decode_upload, encode_webp};

pub(crate) fn render_avatar(bytes: &[u8]) -> Result<Vec<u8>, ProfileError> {
    let image = decode_upload(bytes).map_err(|_| ProfileError::UnsupportedImage)?;
    let side = image.width().min(image.height());
    let square = image
        .crop_imm(
            (image.width() - side) / 2,
            (image.height() - side) / 2,
            side,
            side,
        )
        .resize_exact(AVATAR_SIDE, AVATAR_SIDE, FilterType::Lanczos3);
    Ok(encode_webp(&square))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{ImageFormat, Rgb, RgbImage};

    use super::*;

    #[test]
    fn a_small_portrait_is_scaled_up_to_a_square_webp() {
        let mut png = Vec::new();
        RgbImage::from_pixel(100, 300, Rgb([10, 120, 80]))
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let avatar = render_avatar(&png).unwrap();

        assert_eq!(image::guess_format(&avatar).unwrap(), ImageFormat::WebP);
        let decoded = image::load_from_memory(&avatar).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (512, 512));
    }

    #[test]
    fn a_text_file_is_unsupported() {
        assert!(matches!(
            render_avatar(b"hello world"),
            Err(ProfileError::UnsupportedImage)
        ));
    }
}

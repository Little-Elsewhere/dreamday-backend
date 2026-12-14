use std::io::Cursor;

use image::{ImageFormat, Rgb, RgbImage};

pub(crate) const GREEN: Rgb<u8> = Rgb([40, 160, 90]);

pub(crate) fn encode(image: &RgbImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), format)
        .unwrap();
    bytes
}

fn gps_exif_segment() -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0".to_vec();
    tiff.extend([1, 0, 0x25, 0x88, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0]);
    tiff.extend([1, 0, 1, 0, 2, 0, 2, 0, 0, 0, b'N', 0, 0, 0, 0, 0, 0, 0]);
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend(tiff);
    let length = u16::try_from(payload.len() + 2).unwrap();
    let mut segment = vec![0xFF, 0xE1];
    segment.extend(length.to_be_bytes());
    segment.extend(payload);
    segment
}

pub(crate) fn photo_with_gps(width: u32, height: u32) -> Vec<u8> {
    let jpeg = encode(
        &RgbImage::from_pixel(width, height, GREEN),
        ImageFormat::Jpeg,
    );
    let mut with_exif = jpeg[..2].to_vec();
    with_exif.extend(gps_exif_segment());
    with_exif.extend(&jpeg[2..]);
    assert!(with_exif.windows(4).any(|window| window == b"Exif"));
    with_exif
}

pub(crate) fn pdf_named_like_an_image() -> Vec<u8> {
    b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n%%EOF".to_vec()
}

pub(crate) fn assert_webp_without_metadata(bytes: &[u8], size: (u32, u32)) {
    assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::WebP);
    let stored = image::load_from_memory(bytes).unwrap();
    assert_eq!((stored.width(), stored.height()), size);
    for marker in [b"Exif".as_slice(), b"EXIF", b"XMP ", b"ICCP"] {
        assert!(!bytes.windows(4).any(|window| window == marker));
    }
}

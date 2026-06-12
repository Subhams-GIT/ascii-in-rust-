use image::ImageReader;
use image::imageops::*;

pub fn resize_grayscale(path: String, width: u32, height: u32){
    let img=ImageReader::open(path).unwrap().decode().unwrap();
    let gray_img=img.grayscale();


    let resizedimage=gray_img.resize_exact(width, height, FilterType::Lanczos3);
    resizedimage.save("output.jpeg").unwrap();
}

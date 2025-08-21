use burn::prelude::*;
use cubecl::wgpu::{AutoGraphicsApi, init_setup_async};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn setup() {
    console_log::init_with_level(log::Level::Debug).unwrap();
    log::info!("Initialising");

    // This improves readability of panics
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    init_setup_async::<AutoGraphicsApi>(
        &cubecl::wgpu::WgpuDevice::DefaultDevice,
        Default::default(),
    )
    .await;
}

#[wasm_bindgen]
pub async fn matmul(matmul_size: usize) {
    log::info!("Running matrix multiplication size = {:?}", matmul_size);

    type B = burn::backend::Wgpu;
    let device = <B as Backend>::Device::default();

    let x: Tensor<B, 2> = Tensor::ones([matmul_size, matmul_size], &device);
    let y: Tensor<B, 2> = Tensor::ones([matmul_size, matmul_size], &device);
    let z = x.matmul(y);

    log::info!(
        "First output value: {:?}",
        z.into_data_async().await.to_vec::<f32>().unwrap()[0]
    )
}

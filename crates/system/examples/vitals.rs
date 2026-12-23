//! Prints what Peeko would see: cargo run -p peekoro-system --example vitals
fn main() {
    let start = std::time::Instant::now();
    let mut sampler = peekoro_system::Sampler::default();
    println!("{:?} in {:?}", sampler.temperatures(), start.elapsed());
    let start = std::time::Instant::now();
    sampler.look_closely();
    println!("opened in {:?}", start.elapsed());
    for _ in 0..3 {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let start = std::time::Instant::now();
        println!("{:?} in {:?}", sampler.sample(), start.elapsed());
    }
}

fn main() {
    let start = std::time::Instant::now();
    let index = munjigi_core::inventory::discover_inventory_index();
    println!(
        "Overview index: {} assets in {:?}",
        index.asset_count(),
        start.elapsed()
    );
    let start = std::time::Instant::now();
    let (_, assets) = munjigi_core::inventory::discover_local_inventory();
    println!("{} assets in {:?}", assets.len(), start.elapsed());
}

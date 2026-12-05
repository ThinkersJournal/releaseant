//! Print the order a workspace's crates must be published in.
//!
//! ```console
//! cargo metadata --no-deps --format-version 1 | cargo run --example plan_order
//! ```

use releaseant::metadata::Metadata;
use releaseant::plan::plan;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = std::io::read_to_string(std::io::stdin())?;
    for c in plan(&Metadata::parse(&json)?)?.order {
        println!("{} {}", c.name, c.version);
    }
    Ok(())
}

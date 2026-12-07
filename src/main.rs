use begemoth::store::Store;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = get_path().ok_or("need path argument")?;
    let mut store = Store::open(path)?;
    let key = b"hello";
    store.put(key, b"world")?;
    let pos = store.get(key);
    println!("1: {:?}", pos);
    store.remove(key)?;
    let pos = store.get(key);
    println!("2: {:?}", pos);
    Ok(())
}

fn get_path() -> Option<String> {
    let mut args = std::env::args();
    args.nth(1)
}

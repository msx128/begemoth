use std::{
    env,
    io::{self, Read, Write},
};

use begemoth::store::Store;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();
    args.next();
    let Some(command) = args.next() else {
        println!("needs command");
        return Ok(());
    };

    let path = env::var("DB_PATH").unwrap_or("data.db".to_owned());

    let mut store = Store::open(path)?;

    match &command[..] {
        "get" => {
            let Some(key) = args.next() else {
                println!("needs key");
                return Ok(());
            };
            let data = store.get(key.as_bytes())?;
            io::stdout().write_all(&data)?;
        }
        "remove" => {
            let Some(key) = args.next() else {
                println!("needs key");
                return Ok(());
            };
            store.remove(key.as_bytes())?;
        }
        "put" => {
            let Some(key) = args.next() else {
                println!("needs key");
                return Ok(());
            };
            let mut buf = Vec::<u8>::new();
            io::stdin().read_to_end(&mut buf)?;
            store.put(key.as_bytes(), &buf)?;
        }
        "list" => {
            let list = store.list();
            io::stdout().write_all(list.as_bytes())?;
        }
        _ => println!("invalid command"),
    }

    Ok(())
}

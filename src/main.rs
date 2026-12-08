use std::{
    env,
    io::{self, Read, Write},
};

use begemoth::store::Store;

// Tasks:
// begemoth put <key> reads the value from stdin, so begemoth put photo < cat.jpg works, and so does echo hi | begemoth put greeting.
// begemoth get <key> writes the raw value to stdout, so begemoth get photo > out.jpg works.
// begemoth remove <key>.
// A --hex flag for binary keys, and maybe begemoth list.
//
//
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();
    if args.len() != 3 {
        println!("need 2 agumetns <command key> get {}", args.len() - 1);
        return Ok(());
    }
    args.next();
    let command = args.next().unwrap();
    let key = args.next().unwrap();

    let path = env::var("DB_PATH").unwrap_or("data.db".to_owned());

    let mut store = Store::open(path)?;

    match &command[..] {
        "get" => {
            let data = store.get(key.as_bytes())?;
            io::stdout().write_all(&data)?;
        }
        "remove" => {
            store.remove(key.as_bytes())?;
        }
        "put" => {
            let mut buf = Vec::<u8>::new();
            io::stdin().read_to_end(&mut buf)?;
            store.put(key.as_bytes(), &buf)?;
        }
        _ => println!("invalid command"),
    }

    Ok(())
}

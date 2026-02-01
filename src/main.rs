use models::Message;
use std::net::TcpListener;
use std::sync::{Arc, Mutex, mpsc};
use std::io::{BufRead, BufReader, Write};
use std::thread;
use std::collections::HashMap;

mod models;
type Tx = mpsc::Sender<Vec<u8>>;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:9000").unwrap();
    
    let connections: Arc<Mutex<HashMap<String, Tx>>> = Arc::new(Mutex::new(HashMap::new()));
    let conversation: Arc<Mutex<HashMap<String, HashMap<String, Vec<Message>>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    loop {
        let (stream, _) = listener.accept().unwrap();

        let (tx, rx) = mpsc::channel::<Vec<u8>>();

        let connections_clone = Arc::clone(&connections);
        let conversation_clone = Arc::clone(&conversation);
        let mut writer = stream.try_clone().unwrap();

        thread::spawn(move || {
            while let Ok(msg) = rx.recv() {
                if writer.write_all(&msg).is_err() {
                    break; 
                }
            }
        });

        let connections_clone2 = Arc::clone(&connections);
        let conversation_clone2 = Arc::clone(&conversation);
        thread::spawn(move || {
            let mut reader = BufReader::new(stream);

            loop {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) => {
                        println!("client disconnected");
                        break;
                    }
                    Ok(_) => {
                        let tmp = line.trim();
                        println!("received: {}", tmp);
                        let parts: Vec<&str> = tmp.split('|').collect();

                        if parts.len() == 4 {
                            let sender_id = parts[0].parse::<i32>().unwrap().to_string();

                            let receiver_id =parts[3].parse::<i32>().unwrap().to_string();

                            let msg = Message::new(parts[2].to_string());
                            let mut conv_lock = conversation_clone2.lock().unwrap();
                            conv_lock
                                .entry(sender_id.clone())
                                .or_insert_with(HashMap::new)
                                .entry(receiver_id.clone())
                                .or_insert_with(Vec::new)
                                .push(msg);

                            connections_clone2
                                .lock()
                                .unwrap()
                                .insert(sender_id.clone(), tx.clone());

                            if let Some(receiver_tx) = connections_clone2
                                .lock()
                                .unwrap()
                                .get(&receiver_id)
                            {
                                let _ = receiver_tx.send(
                                    format!("From {}: {}\n", sender_id, parts[2])
                                        .into_bytes(),
                                );
                            }
                        } else {
                            println!("Malformed message: {}", tmp);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error reading from client: {}", e);
                        break;
                    }
                }
            }
        });
    }
}

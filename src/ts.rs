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

    // Shared state
    let connections: Arc<Mutex<HashMap<String, Tx>>> = Arc::new(Mutex::new(HashMap::new()));
    let conversation: Arc<Mutex<HashMap<String, HashMap<String, Vec<Message>>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    loop {
        // Accept a new connection
        let (stream, _) = listener.accept().unwrap();

        // Create a channel for sending messages to this client
        let (tx, rx) = mpsc::channel::<Vec<u8>>();

        let connections_clone = Arc::clone(&connections);
        let conversation_clone = Arc::clone(&conversation);
        let mut writer = stream.try_clone().unwrap();

        // Writer thread: sends messages from rx to the client
        thread::spawn(move || {
            while let Ok(msg) = rx.recv() {
                if writer.write_all(&msg).is_err() {
                    break; // client disconnected
                }
            }
        });

        // Reader thread: reads messages from client and routes them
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
                            // Parse sender/receiver IDs
                            let sender_id = if parts[0].parse::<f32>().unwrap() >= 0.5 {
                                "1".to_string()
                            } else {
                                "0".to_string()
                            };

                            let receiver_id = if parts[3].parse::<f32>().unwrap() >= 0.5 {
                                "1".to_string()
                            } else {
                                "2".to_string()
                            };

                            // Store the message in conversation
                            let msg = Message::new(parts[2].to_string());
                            let mut conv_lock = conversation_clone2.lock().unwrap();
                            conv_lock
                                .entry(sender_id.clone())
                                .or_insert_with(HashMap::new)
                                .entry(receiver_id.clone())
                                .or_insert_with(Vec::new)
                                .push(msg);

                            // Store the sender channel in connections (clone tx)
                            connections_clone2
                                .lock()
                                .unwrap()
                                .insert(sender_id.clone(), tx.clone());

                            // Forward the message to receiver if connected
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

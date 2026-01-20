use models::Message;
use std::net::{TcpListener,TcpStream};
use std::sync::{Arc, Mutex};
use std::io::{BufRead,BufReader,Write,Read};
use std::thread;
use std::collections::HashMap;
use std::vec::Vec; 



mod models;


fn main() {
   let mess= Message::new("Hello, world!".to_string());
   
   let listener=TcpListener::bind("127.0.0.1:9000".to_string()).unwrap();
   let mut sender: HashMap<String, Vec<Message>>=HashMap::new();
   let mut conversation: HashMap<String,HashMap<String,Vec<Message>>>=HashMap::new();
   
   loop{

    let (mut stream,_)=listener.accept().unwrap();
   let mut reader=BufReader::new(stream.try_clone().unwrap());
   let mut writer=stream;
   loop{
       let mut line=String::new();
       match reader.read_line(&mut line){
        Ok(0)=>{
            println!("client disconnected");
            break;
        }
        Ok(_)=>{
            let tmp=line.trim();
            println!("received:{}",tmp);
            let  parts:Vec<&str>=tmp.split('|').collect();
            if parts.len()==4{
                let mut f:f32=parts[0].parse().unwrap();
                let mut id=1;
                if f>=0.5{
                    id=1;
                }else{
                    id=0;
                }
                f=parts[3].parse().unwrap();
                let mut recid=1;
                if f>=0.5{
                    recid=1;
                }else{
                    recid=2;
                }
                let msg=Message::new(parts[2].to_string());
                conversation
                    .entry(id.to_string())
                    .or_insert_with(HashMap::new)
                    .entry(recid.to_string())
                    .or_insert_with(Vec::new)
                    .push(msg);
                println!("len of connections {}",conversation.len());


            }else{
                writeln!(writer,"your message is incorrect boof");
            }
            if let Err(e) = writeln!(writer, "You said: {}", line) {
                    eprintln!("Failed to write to client: {}", e);
                    break;
                }
        }
        Err(e) => {
                eprintln!("Error reading from client: {}", e);
                break;
            }
       }
   }



//    loop{
//     let mut buffer=[0;1024];
//     match  stream.read(&mut buffer){
//         Ok(0)=>{break;}
//         Ok(n)=>{
//             println!("received a message :{}",String::from_utf8_lossy(&buffer));
//         }
//          Err(e) => {break;},
//     }
     

//    }
}

  

}


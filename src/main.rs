use models::Message;
use std::net::{TcpListener,TcpStream};
use std::io::{BufRead,BufReader,Write,Read};
use std::thread;
use std::collections::HashMap;
use std::vec::Vec; 



mod models;


fn main() {
   let mess= Message::new("Hello, world!".to_string());
   
   let listener=TcpListener::bind("127.0.0.1:9000".to_string()).unwrap();
   let mut users: HashMap<&str, Vec<Message>>=HashMap::new();
   

   loop{

    let (mut stream,_)=listener.accept().unwrap();
    
   loop{
    let mut buffer=[0;1024];
    match  stream.read(&mut buffer){
        Ok(0)=>{break;}
        Ok(n)=>{
            println!("received a message :{}",String::from_utf8_lossy(&buffer));
        }
         Err(e) => {break;},
    }
     

   }
}

  

}


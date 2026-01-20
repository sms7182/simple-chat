use std::time::{SystemTime, UNIX_EPOCH};
use std::fmt::{Formatter, Result as FmtResult, Display};

pub struct Message {
    content: String,
    time: u128
}

impl Message{
    pub fn new(content:String)->Self{
        let created_at_ms=SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time wen backwards")
            .as_millis();

        Self{
            content,
            time:created_at_ms
        }
    }

}

impl Display for Message{
    fn fmt(&self,f:&mut Formatter)-> FmtResult {
        write!(f,"message time is {} for content{}",self.time,self.content)
    }
}
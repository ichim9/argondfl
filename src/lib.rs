type WS=tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>;

use std::fmt;
use tungstenite::{client, Message};
use std::collections::HashMap;

pub struct CCAPI{
    websocket:WS,
}

#[derive(Debug, PartialEq)]
pub enum Mode{
    Play,
    Code,
    Spawn,
    Build
}
impl Mode{
    pub fn from_str(string:&str) -> Option<Self>{
        match string{
            "play"=>Some(Self::Play),
            "code"=>Some(Self::Code),
            "spawn"=>Some(Self::Spawn),
            "build"=>Some(Self::Build),
            _=>None
        }
    }
}
impl fmt::Display for Mode{
    fn fmt(&self,f:&mut fmt::Formatter) -> fmt::Result{
        match &self{
            Self::Build=>write!(f,"build"),
            Self::Code=>write!(f,"code"),
            Self::Play=>write!(f,"play"),
            Self::Spawn=>write!(f,"spawn"),
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum Scope{
    Default,
    Inventory,
    Movement,
    ReadPlot,
    WriteCode,
    ClearPlot
}
impl fmt::Display for Scope{
    fn fmt(&self,f:&mut fmt::Formatter) -> fmt::Result{
        match &self{
            Self::Default=>write!(f,"default"),
            Self::Inventory=>write!(f,"inventory"),
            Self::Movement=>write!(f,"movement"),
            Self::ReadPlot=>write!(f,"read_plot"),
            Self::WriteCode=>write!(f,"write_code"),
            Self::ClearPlot=>write!(f,"clear_plot"),
        }
    }
}
impl Scope{
    pub fn from_str(string:&str) -> Option<Self>{
        match string{
            "default"=>Some(Self::Default),
            "clear_plot"=>Some(Self::ClearPlot),
            "inventory"=>Some(Self::Inventory),
            "movement"=>Some(Self::Movement),
            "read_plot"=>Some(Self::ReadPlot),
            "write_code"=>Some(Self::WriteCode),
            _=>None
        }
    }
}
impl CCAPI{
    pub fn set_inv(&mut self,item:Item,slot:u8){
        let scopes = &Self::scopes(self);
        if scopes.contains(&Scope::Inventory){
            let mut summary = format!("[{{count: {}, Slot: {}b, components: {{\"minecraft:custom_data\": {{PublicBukkitValues: ",item.count,slot);
            let mut i: usize = 0;
            for (mut k,mut v) in item.components.clone(){
                i+=1;
                k = k.replace("\\","\\\\").replace("\"","\\\"");
                v = v.replace("\\","\\\\").replace("\"","\\\"");
                summary = format!("{}{{\"hypercube:{k}\":\"{v}\"}}",summary);
                if i < item.components.clone().len(){
                    summary=format!("{summary},");
                }
            summary = format!("setinv {summary}}}}}, id: \"minecraft:{}\"}}]",item.material);
            self.websocket.send(Message::text(summary.as_str())).unwrap();
        }}
    }
    pub fn wait_ticks(ticks:u64){
        std::thread::sleep(std::time::Duration::from_millis(ticks*50));
    }
    pub fn close(mut self){
        self.websocket.close(None).ok();
    }
    pub fn new() -> Option<Self>{
        let connection = client::connect("ws://localhost:31375");
        match connection{
            Ok(v)=>{Some(Self{websocket:v.0})}
            Err(_)=>{None}
        }
    }
    pub fn set_mode(&mut self,mode:Mode){
        if mode == Mode::Spawn{
            self.websocket.send(Message::text("spawn")).ok();
        }else{
            self.websocket.send(Message::text(format!("mode {mode}"))).ok();
        }
    }
    pub fn mode(&mut self) -> Option<Mode>{
        let scopes = &Self::scopes(self);
        if scopes.contains(&Scope::Movement){
            self.websocket.send(Message::text("mode")).ok();
            let split_segment = self.websocket.read().ok().unwrap();
            let split_list: Vec<&str> = split_segment.to_text().unwrap().split_whitespace().collect();
            if split_list.len() >= 1{
                Mode::from_str(split_list[0])
            }else{
                None
            }
        }else{
            None
        }
    }
    pub fn request_scope(&mut self,vector:Vec<Scope>){
        if vector.len() == 0{
            return ();
        }
        let mut summary: Vec<String> = Vec::new();
        for i in vector{
            summary.push(i.to_string());
        }
        self.websocket.send(Message::text(format!("scopes {}",summary.join(" ")))).ok();
        loop{
            if self.websocket.read().ok().unwrap_or(Message::text("")).to_text().unwrap() == "auth"{
                break
            }
        }
    }
    pub fn scopes(&mut self) -> Vec<Scope>{
        let mut summary: Vec<Scope> = Vec::new();
        self.websocket.send(Message::text("scopes")).ok();
        let response = self.websocket.read().ok();
        for i in response.unwrap().to_text().unwrap().split_whitespace().collect::<Vec<&str>>(){
            if let Some(trans) = Scope::from_str(i){
                summary.push(trans)
            }
        }
        summary
    }
}

pub struct Item{
    count:u8,
    material:String,
    components:HashMap<String,String>
}

impl Item{
    pub fn new(material:String,count:u8) -> Self{
        Self {
            count,
            material,
            components:HashMap::new()
        }
    }
    pub fn get_material(&self) -> String{
        self.material.clone()
    }
    pub fn set_material(&mut self,material:String){
        self.material=material
    }
    pub fn get_count(&self) -> u8{
        self.count
    }
    pub fn set_count(&mut self,count:u8){
        self.count=count
    }
    pub fn set_tag(&mut self,key:String,value:String){
        self.components.insert(key,value);
    }
    pub fn remove_tag(&mut self,key:&String){
        self.components.remove(key);
    }
    pub fn get_tags(&self) -> HashMap<String,String>{
        self.components.clone()
    }
}

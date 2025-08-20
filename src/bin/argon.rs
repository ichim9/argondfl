use argondfl::*;

fn main(){
    let c = CCAPI::new();
    match c{
        Some(mut socket)=>{
            socket.request_scope(vec![
                Scope::Inventory
            ]);
            let mut i = Item::new("oak_button".to_string(),1);
            i.set_tag("def".to_string(), "abc".to_string());
            socket.set_inv(i,0);
        }
        _=>{}
    }
}

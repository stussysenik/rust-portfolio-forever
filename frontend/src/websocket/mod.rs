//! WebSocket client for real-time updates

use wasm_bindgen::prelude::*;
use web_sys::{WebSocket, MessageEvent, ErrorEvent, CloseEvent};

pub struct RealtimeSocket {
    ws: Option<WebSocket>,
    url: String,
}

impl RealtimeSocket {
    pub fn new(url: &str) -> Self {
        let mut socket = Self {
            ws: None,
            url: url.to_string(),
        };
        socket.connect();
        socket
    }
    
    fn connect(&mut self) {
        if let Ok(ws) = WebSocket::new(&self.url) {
            ws.set_binary_type(web_sys::BinaryType::Arraybuffer);
            
            let onmessage = Closure::wrap(Box::new(|e: MessageEvent| {
                if let Ok(text) = e.data().dyn_into::<js_sys::JsString>() {
                    let _ = text;
                    // Handle message
                }
            }) as Box<dyn FnMut(_)>);
            
            ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
            onmessage.forget();
            
            self.ws = Some(ws);
        }
    }
    
    pub fn send(&self, message: &str) {
        if let Some(ref ws) = self.ws {
            let _ = ws.send_with_str(message);
        }
    }
}

impl Clone for RealtimeSocket {
    fn clone(&self) -> Self {
        Self::new(&self.url)
    }
}

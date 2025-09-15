import React, { useEffect, useState, useRef } from "react";

function App(){
  const[message, setMessage] = useState([]);
  const[input, setInput] = useState("");
  const ws = useRef(null);

  useEffect(() => {
    ws.connect = new WebSocket("ws://127.0.0.1:3000/ws");

    ws.current.onopen = () => {
      console.log("Connected to WebSocket server")
    };

    ws.current.onmessage = (event) => {
      setMessage((prev) => [...prev, event.data]);
    };

    ws.current.onclose = () => {
      console.log("Disconnected from WebSocket server");
    };

    return () => ws.current.close();
  }, []);

  const sendMessage = () => {
    if(ws.current && input.trim() !== ""){
      ws.current.send(input);
      setInput("");
    }
  }

  return (
    <div style={{ padding: "20px" }}>
      <h2>Rust + React Chat</h2>
      <div
        style={{
          border: "1px solid gray",
          padding: "10px",
          height: "200px",
          overflowY: "auto",
          marginBottom: "10px",
        }}
      >
        {message.map((msg, idx) => (
          <div key={idx}>{msg}</div>
        ))}
      </div>
      <input
        type="text"
        value={input}
        onChange={(e) => setInput(e.target.value)}
        onKeyDown={(e) => e.key === "Enter" && sendMessage()}
        placeholder="Type a message..."
      />
      <button onClick={sendMessage}>Send</button>
    </div>
  );
}

export default App;

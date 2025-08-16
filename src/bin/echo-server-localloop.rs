use tokio::{io::{self, AsyncReadExt, AsyncWriteExt}, net::TcpStream};


#[tokio::main]
async fn main() -> io::Result<()> {
    let socket = TcpStream::connect("127.0.0.1:6142").await?;

    
    let (mut rd, mut wr) = io::split(socket);
    
    #[allow(unused_must_use)]
    let t = tokio::spawn(
        async move {
            // write on background
            wr.write_all(b"hello\r\n").await;
            wr.write_all(b"world\r\n").await;
            
            Ok::<_, io::Error>(());
            
        }
    );
    
    let mut buf = vec![0; 128];
    
    loop {
        let n = rd.read(&mut buf).await.unwrap();
        if n == 0 {
            break;
        }
        println!("GOT {:?}", &buf[..n]);
    }

    t.await?;

    Ok(())
    
}
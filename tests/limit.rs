use std::io::{Read, Write};
use std::net::TcpListener;

use yomitan_api::{Client, Error};

#[tokio::test]
async fn enforces_the_response_limit() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().take(2) {
            let mut stream = stream.unwrap();
            let _ = stream.read(&mut [0; 1024]);
            // No Content-Length, so only the streamed size can trip the limit.
            let _ =
                stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"version\":1}");
        }
    });
    let client = Client::new(url).unwrap();

    let small = client.clone().with_max_response_bytes(13);
    assert_eq!(small.server_version().await.unwrap().version, 1);
    let too_small = client.with_max_response_bytes(12);
    assert!(matches!(
        too_small.server_version().await,
        Err(Error::TooLarge { .. })
    ));
}

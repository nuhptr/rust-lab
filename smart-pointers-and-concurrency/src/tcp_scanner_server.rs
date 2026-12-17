use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::{self, JoinHandle};

/**
Memproses satu baris perintah protokol pemindai TCP CXB Parcels dan
mengembalikan baris respons yang akan dikirim kembali ke klien.
*/
pub fn handle_scanner_command(raw_command: &str) -> String {
    let trimmed_command = raw_command.trim();

    if trimmed_command == "PING" {
        return String::from("PONG");
    }

    if let Some(tracking_code) = trimmed_command.strip_prefix("SCAN ") {
        let clean_code = tracking_code.trim();

        if !clean_code.is_empty() {
            return format!("OK:SCANNED:{clean_code}");
        }
    }

    String::from("ERR:UNKNOWN_COMMAND")
}

/**
Menangani satu koneksi `TcpStream` klien dengan membaca satu baris perintah,
memprosesnya, lalu menulis baris balasan dan menutup koneksi dengan bersih.
*/
fn handle_client_connection(mut client_stream: TcpStream) {
    let reader_stream = match client_stream.try_clone() {
        Ok(cloned_stream) => cloned_stream,
        Err(_) => return,
    };

    let mut line_reader = BufReader::new(reader_stream);
    let mut incoming_line = String::new();

    if line_reader.read_line(&mut incoming_line).is_ok() {
        let response_body = handle_scanner_command(&incoming_line);
        let formatted_response = format!("{response_body}\n");
        let _ = client_stream.write_all(formatted_response.as_bytes());
        let _ = client_stream.flush();
    }
}

/**
Menjalankan server pemindai TCP multi-threaded pada loopback `127.0.0.1:0`
(ephemeral port) yang melayani tepat `expected_requests` koneksi lalu berhenti
secara bersih agar demo dan pengujian tidak pernah menggantung.
*/
pub fn start_ephemeral_scanner_server(
    expected_requests: usize,
) -> io::Result<(SocketAddr, JoinHandle<usize>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let bound_address = listener.local_addr()?;

    let server_handle = thread::spawn(move || {
        let mut connection_handles = Vec::with_capacity(expected_requests);
        let mut handled_count = 0;

        for client_stream in listener.incoming().take(expected_requests).flatten() {
            handled_count += 1;

            let worker_handle = thread::spawn(move || {
                handle_client_connection(client_stream);
            });

            connection_handles.push(worker_handle);
        }

        for worker_handle in connection_handles {
            let _ = worker_handle.join();
        }

        handled_count
    });

    Ok((bound_address, server_handle))
}

/**
Mengirim satu baris perintah pemindai ke server TCP pada `server_address`
dan mengembalikan respons teks yang sudah dibersihkan dari newline.
*/
pub fn send_scanner_command(server_address: SocketAddr, command_line: &str) -> io::Result<String> {
    let mut client_stream = TcpStream::connect(server_address)?;
    let wire_payload = format!("{command_line}\n");

    client_stream.write_all(wire_payload.as_bytes())?;
    client_stream.flush()?;

    let mut response_reader = BufReader::new(client_stream);
    let mut response_line = String::new();
    response_reader.read_line(&mut response_line)?;

    Ok(response_line.trim().to_string())
}

/**
Mendemonstrasikan server TCP multi-threaded loopback CXB Parcels yang menerima
beberapa perintah pemindaian klien lalu melakukan shutdown bersih.
*/
pub fn run_demo() {
    let demo_commands = ["PING", "SCAN CXB-2026-880"];

    match start_ephemeral_scanner_server(demo_commands.len()) {
        Ok((server_address, server_handle)) => {
            println!("Server pemindai TCP aktif di {server_address}");

            for command in demo_commands {
                match send_scanner_command(server_address, command) {
                    Ok(response) => println!("  Kirim '{command}' -> Terima '{response}'"),
                    Err(error) => println!("  Gagal mengirim '{command}': {error}"),
                }
            }

            let served_count = server_handle
                .join()
                .expect("server TCP tidak boleh panic saat shutdown");
            println!("Server TCP berhenti bersih setelah melayani {served_count} koneksi.");
        }
        Err(error) => {
            println!("Gagal menjalankan server TCP loopback: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_protocol_commands_correctly() {
        assert_eq!(handle_scanner_command("PING\n"), "PONG");
        assert_eq!(
            handle_scanner_command("SCAN CXB-555\r\n"),
            "OK:SCANNED:CXB-555"
        );
        assert_eq!(handle_scanner_command("SCAN   "), "ERR:UNKNOWN_COMMAND");
        assert_eq!(handle_scanner_command("DROP ALL"), "ERR:UNKNOWN_COMMAND");
    }

    #[test]
    fn serves_multiple_concurrent_tcp_clients_and_shuts_down_cleanly() {
        let (server_address, server_handle) =
            start_ephemeral_scanner_server(3).expect("server loopback harus berhasil bind");

        let commands = ["PING", "SCAN CXB-901", "SCAN CXB-902"];
        let mut client_handles = Vec::with_capacity(commands.len());

        for command in commands {
            let owned_command = command.to_string();

            let client_handle = thread::spawn(move || {
                send_scanner_command(server_address, &owned_command)
                    .expect("permintaan TCP klien harus berhasil")
            });

            client_handles.push(client_handle);
        }

        let mut responses: Vec<String> = client_handles
            .into_iter()
            .map(|handle| handle.join().expect("thread klien tidak boleh panic"))
            .collect();
        responses.sort();

        let served_count = server_handle
            .join()
            .expect("thread server harus berhenti bersih");

        assert_eq!(served_count, 3);
        assert_eq!(
            responses,
            vec![
                String::from("OK:SCANNED:CXB-901"),
                String::from("OK:SCANNED:CXB-902"),
                String::from("PONG"),
            ]
        );
    }
}

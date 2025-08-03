use crate::cli::{print_error, print_info};
use crate::grpc::dafs::messaging_service_client::MessagingServiceClient;
use crate::grpc::dafs::{
    CreateRoomRequest, JoinRoomRequest, ListMessagesRequest, ListRoomsRequest, SendMessageRequest,
    SendRoomMessageRequest, SetStatusRequest,
};
use std::io::{self, Write};
use tonic::transport::Channel;

async fn create_messaging_client(
) -> Result<MessagingServiceClient<Channel>, Box<dyn std::error::Error>> {
    let channel = Channel::from_static("http://[::1]:50051")
        .connect()
        .await?;
    Ok(MessagingServiceClient::new(channel))
}

pub async fn run() {
    print_info("Starting interactive messaging shell...");

    loop {
        print!("msg> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }

        let input = line.trim();
        let args: Vec<&str> = input.split_whitespace().collect();
        if args.is_empty() {
            continue;
        }

        let command = args[0];
        match command {
            "send" => {
                if args.len() < 3 {
                    print_error("Usage: send <peer_id> <message>");
                    continue;
                }
                let peer_id = args[1];
                let message = args[2..].join(" ");
                match create_messaging_client().await {
                    Ok(mut client) => {
                        let req = tonic::Request::new(SendMessageRequest {
                            recipient_id: peer_id.to_string(),
                            encrypted_content: message.as_bytes().to_vec(),
                            message_type: "text".to_string(),
                        });
                        if let Err(e) = client.send_message(req).await {
                            print_error(&format!("gRPC error: {}", e));
                        }
                    }
                    Err(e) => print_error(&format!("Failed to create client: {}", e)),
                }
            }
            "send-room" => {
                if args.len() < 3 {
                    print_error("Usage: send-room <room_id> <message>");
                    continue;
                }
                let room_id = args[1];
                let message = args[2..].join(" ");
                match create_messaging_client().await {
                    Ok(mut client) => {
                        let req = tonic::Request::new(SendRoomMessageRequest {
                            room_id: room_id.to_string(),
                            encrypted_content: message.as_bytes().to_vec(),
                        });
                        if let Err(e) = client.send_room_message(req).await {
                            print_error(&format!("gRPC error: {}", e));
                        }
                    }
                    Err(e) => print_error(&format!("Failed to create client: {}", e)),
                }
            }
            "list-messages" => {
                if args.len() < 2 {
                    print_error("Usage: list-messages <room_id>");
                    continue;
                }
                let room_id = args[1];
                match create_messaging_client().await {
                    Ok(mut client) => {
                        let req = tonic::Request::new(ListMessagesRequest {
                            room_id: room_id.to_string(),
                        });
                        match client.list_messages(req).await {
                            Ok(resp) => {
                                let resp = resp.into_inner();
                                if resp.messages.is_empty() {
                                    print_info("No messages in this room.");
                                } else {
                                    for msg in resp.messages {
                                        println!(
                                            "[{}] {}: {}",
                                            msg.timestamp,
                                            msg.sender_id,
                                            String::from_utf8_lossy(&msg.encrypted_content)
                                        );
                                    }
                                }
                            }
                            Err(e) => print_error(&format!("gRPC error: {}", e)),
                        }
                    }
                    Err(e) => print_error(&format!("Failed to create client: {}", e)),
                }
            }
            "list-rooms" => match create_messaging_client().await {
                Ok(mut client) => {
                    let req = tonic::Request::new(ListRoomsRequest {});
                    match client.list_rooms(req).await {
                        Ok(resp) => {
                            let resp = resp.into_inner();
                            if resp.rooms.is_empty() {
                                print_info("No rooms found.");
                            } else {
                                for room in resp.rooms {
                                    println!("- {} ({} participants)", room.name, room.participants.len());
                                }
                            }
                        }
                        Err(e) => print_error(&format!("gRPC error: {}", e)),
                    }
                }
                Err(e) => print_error(&format!("Failed to create client: {}", e)),
            },
            "whoami" => {
                // This command doesn't have a gRPC equivalent, so we just print a message
                print_info("This command is not available in the messaging shell.");
            }
            "help" => {
                println!("Available commands: send, send-room, list-messages, list-rooms, whoami, exit");
            }
            "exit" | "quit" => {
                break;
            }
            _ => {
                print_error(&format!("Unknown command: {}", command));
            }
        }
    }
}

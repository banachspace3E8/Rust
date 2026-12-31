//Shishir Khanal
//Dec 26, 2026
//filter and find methods
//Predicate: function/closure that returns a boolean

#[derive(Debug, PartialEq, Eq)]
enum ChannelType{
    Comedy,
    News,
    ProgrammingTutorials
}

#[derive(Debug)]
struct TVChannel{
    name: String,
    channel_type: ChannelType
}

fn main(){
    let channels = [
        TVChannel{
            name: String::from("CBS"),
            channel_type: ChannelType::Comedy
        },
        TVChannel{
            name: String::from("RustLive"),
            channel_type: ChannelType::ProgrammingTutorials
        },
        TVChannel{
            name: String::from("NBC"),
            channel_type: ChannelType::News
        },
        TVChannel{
            name: String::from("RustTV"),
            channel_type: ChannelType::ProgrammingTutorials
        }
    ];
    //ALl logic
    let all_are_rust = channels
                            .iter()
                            .all(|channel| channel.channel_type == ChannelType::ProgrammingTutorials );
    println!("{all_are_rust}");

    let good_channels = channels
                                    .iter()
                                    .filter(|channel|{channel.channel_type == ChannelType::ProgrammingTutorials})
                                    .map(|channel|{channel.name.clone()})
                                    .collect::<Vec<String>>();
    println!("{}", good_channels.len() == channels.len());

    let good_channel = channels
                                        .iter()
                                        .find(|channel|{channel.channel_type == ChannelType::ProgrammingTutorials});

    //println!("{good_channel:?}");

    //any logic
    let any_are_rust = channels
                            .iter()
                            .any(|channel| channel.channel_type == ChannelType::ProgrammingTutorials);
    println!("{any_are_rust}");


    match good_channel{
        Some(channel) => println!("Great choice to watch {channel:?}"),
        None => println!("There was no Rust programming on the TV (literally and metaphorically)")
    }
    
    println!("{}", good_channel.is_some());
                                        
}
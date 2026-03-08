mod extract;
mod insert;

use clap::{Arg, Command};

fn main() -> std::io::Result<()> {
    let mut cli = Command::new("unmar")
        .version("0.1.0")
        .author("jd")
        .about("Extracts, creates, or lists MAR archives")
        .arg(
            Arg::new("extract")
                .short('e')
                .long("extract")
                .value_names(["FILE", "DIR"])
                .help("Extract the specified MAR file to the given directory (default: current directory)")
                .num_args(1..=2)
        )
        .arg(
            Arg::new("insert")
                .short('i')
                .long("insert")
                .value_names(["FILE", "DIR"])
                .help("Create a MAR file from files in the given directory (default: current directory)")
                .num_args(1..=2)
        )
        .arg(
            Arg::new("list")
                .short('l')
                .long("list")
                .value_name("FILE")
                .help("List contents of the specified MAR file")
                .num_args(1)
        );

    let matches = cli.clone().get_matches();

    match (
        matches.get_many::<String>("extract"),
        matches.get_many::<String>("insert"),
        matches.get_one::<String>("list")
    ) {
        (Some(mut values), None, None) => {
            let filename = values.next().unwrap();
            let dir = values.next();
            extract::extract_mar(filename, dir.map(|d| d.as_str()))
        },
        (None, Some(mut values), None) => {
            let filename = values.next().unwrap();
            let dir = values.next();
            insert::insert_mar(filename, dir.map(|d| d.as_str()))
        },
        (None, None, Some(filename)) => extract::list_mar(filename),
        _ => {
            cli.print_help().expect("Failed to print help");
            println!();
            Ok(())
        }
    }
}

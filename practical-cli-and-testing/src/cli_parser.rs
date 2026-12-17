use std::fmt;

/**
Daftar perintah CLI yang didukung oleh utilitas operasional `cxb-desk`.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeskCommand {
    Register {
        tracking_code: String,
        destination_city: String,
        weight_grams: u32,
        is_express: bool,
    },
    Track {
        tracking_code: String,
    },
    Summary {
        destination_filter: Option<String>,
    },
    Help,
}

/**
Kesalahan parsing argumen baris perintah `cxb-desk`.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliParseError {
    MissingCommand,
    UnknownCommand(String),
    MissingArgument(&'static str),
    InvalidWeight(String),
    UnexpectedArgument(String),
}

impl fmt::Display for CliParseError {
    /**
    Memformat pesan kesalahan CLI agar operator langsung mengetahui argumen yang kurang atau salah.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCommand => formatter
                .write_str("Perintah tidak ditemukan. Gunakan: register | track | summary | help"),
            Self::UnknownCommand(command_name) => {
                write!(formatter, "Perintah tidak dikenali: '{command_name}'")
            }
            Self::MissingArgument(argument_name) => {
                write!(formatter, "Argumen wajib tidak diisi: <{argument_name}>")
            }
            Self::InvalidWeight(raw_weight) => {
                write!(
                    formatter,
                    "Nilai berat harus berupa angka bulat positif: '{raw_weight}'"
                )
            }
            Self::UnexpectedArgument(extra_argument) => {
                write!(
                    formatter,
                    "Argumen atau flag tidak dikenali: '{extra_argument}'"
                )
            }
        }
    }
}

impl std::error::Error for CliParseError {}

/**
Mem-parsing iterator argumen `&str` (tanpa nama binary di posisi pertama)
menjadi perintah terstruktur `DeskCommand` agar mudah diuji tanpa memblokir `stdin`.
*/
pub fn parse_cli_arguments<'input, Arguments>(
    arguments: Arguments,
) -> Result<DeskCommand, CliParseError>
where
    Arguments: IntoIterator<Item = &'input str>,
{
    let mut iterator = arguments.into_iter();
    let command_name = iterator.next().ok_or(CliParseError::MissingCommand)?;

    match command_name {
        "register" => parse_register_command(&mut iterator),
        "track" => parse_track_command(&mut iterator),
        "summary" => parse_summary_command(&mut iterator),
        "help" | "--help" | "-h" => Ok(DeskCommand::Help),
        unknown => Err(CliParseError::UnknownCommand(unknown.to_string())),
    }
}

/**
Mem-parsing sub-perintah `register <TRACKING_CODE> <DESTINATION> <WEIGHT_GRAMS> [--express]`.
*/
fn parse_register_command<'input>(
    iterator: &mut impl Iterator<Item = &'input str>,
) -> Result<DeskCommand, CliParseError> {
    let tracking_code = iterator
        .next()
        .ok_or(CliParseError::MissingArgument("tracking_code"))?
        .to_string();

    let destination_city = iterator
        .next()
        .ok_or(CliParseError::MissingArgument("destination_city"))?
        .to_string();

    let raw_weight = iterator
        .next()
        .ok_or(CliParseError::MissingArgument("weight_grams"))?;

    let weight_grams = raw_weight
        .parse::<u32>()
        .map_err(|_| CliParseError::InvalidWeight(raw_weight.to_string()))?;

    let mut is_express = false;

    for remaining_argument in iterator {
        if remaining_argument == "--express" {
            is_express = true;
        } else {
            return Err(CliParseError::UnexpectedArgument(
                remaining_argument.to_string(),
            ));
        }
    }

    Ok(DeskCommand::Register {
        tracking_code,
        destination_city,
        weight_grams,
        is_express,
    })
}

/**
Mem-parsing sub-perintah `track <TRACKING_CODE>`.
*/
fn parse_track_command<'input>(
    iterator: &mut impl Iterator<Item = &'input str>,
) -> Result<DeskCommand, CliParseError> {
    let tracking_code = iterator
        .next()
        .ok_or(CliParseError::MissingArgument("tracking_code"))?
        .to_string();

    if let Some(extra_argument) = iterator.next() {
        return Err(CliParseError::UnexpectedArgument(
            extra_argument.to_string(),
        ));
    }

    Ok(DeskCommand::Track { tracking_code })
}

/**
Mem-parsing sub-perintah `summary [--city <DESTINATION_CITY>]`.
*/
fn parse_summary_command<'input>(
    iterator: &mut impl Iterator<Item = &'input str>,
) -> Result<DeskCommand, CliParseError> {
    let mut destination_filter = None;

    if let Some(flag_name) = iterator.next() {
        if flag_name != "--city" {
            return Err(CliParseError::UnexpectedArgument(flag_name.to_string()));
        }

        let city_name = iterator
            .next()
            .ok_or(CliParseError::MissingArgument("destination_city"))?;

        destination_filter = Some(city_name.to_string());
    }

    if let Some(extra_argument) = iterator.next() {
        return Err(CliParseError::UnexpectedArgument(
            extra_argument.to_string(),
        ));
    }

    Ok(DeskCommand::Summary { destination_filter })
}

/**
Mengeksekusi `DeskCommand` secara deterministik dan mengembalikan ringkasan
respons teks untuk ditampilkan ke terminal operator.
*/
pub fn execute_command(command: &DeskCommand) -> String {
    match command {
        DeskCommand::Register {
            tracking_code,
            destination_city,
            weight_grams,
            is_express,
        } => {
            let service_label = if *is_express { "EXPRESS" } else { "REGULAR" };

            format!(
                "TERDAFTAR: {tracking_code} -> {destination_city} ({weight_grams}g, {service_label})"
            )
        }
        DeskCommand::Track { tracking_code } => {
            format!("STATUS {tracking_code}: Sedang disortir di Hub Pusat CXB")
        }
        DeskCommand::Summary { destination_filter } => match destination_filter {
            Some(city_name) => format!("RINGKASAN HUB: Menampilkan paket tujuan {city_name}"),
            None => String::from("RINGKASAN HUB: Menampilkan seluruh paket aktif"),
        },
        DeskCommand::Help => {
            String::from("Penggunaan: cxb-desk <register|track|summary|help> [argumen]")
        }
    }
}

/**
Mendemonstrasikan parsing dan eksekusi beberapa simulasi perintah CLI `cxb-desk`.
*/
pub fn run_demo() {
    let sample_invocations: [&[&str]; 3] = [
        &["register", "CXB-2026-501", "Bandung", "1750", "--express"],
        &["track", "CXB-2026-501"],
        &["summary", "--city", "Bandung"],
    ];

    for raw_arguments in sample_invocations {
        match parse_cli_arguments(raw_arguments.iter().copied()) {
            Ok(command) => {
                println!("  $ cxb-desk {}", raw_arguments.join(" "));
                println!("    => {}", execute_command(&command));
            }
            Err(error) => {
                println!("  Gagal parsing: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_register_command_with_express_flag() {
        let parsed = parse_cli_arguments(["register", "CXB-100", "Medan", "2400", "--express"])
            .expect("perintah register harus valid");

        assert_eq!(
            parsed,
            DeskCommand::Register {
                tracking_code: String::from("CXB-100"),
                destination_city: String::from("Medan"),
                weight_grams: 2_400,
                is_express: true,
            }
        );
    }

    #[test]
    fn parses_track_and_summary_commands() {
        let track_command = parse_cli_arguments(["track", "CXB-200"]).expect("track harus valid");
        let summary_all = parse_cli_arguments(["summary"]).expect("summary tanpa filter valid");
        let summary_city =
            parse_cli_arguments(["summary", "--city", "Solo"]).expect("summary kota valid");

        assert_eq!(
            track_command,
            DeskCommand::Track {
                tracking_code: String::from("CXB-200")
            }
        );
        assert_eq!(
            summary_all,
            DeskCommand::Summary {
                destination_filter: None
            }
        );
        assert_eq!(
            summary_city,
            DeskCommand::Summary {
                destination_filter: Some(String::from("Solo"))
            }
        );
    }

    #[test]
    fn rejects_invalid_arguments_and_unknown_commands() {
        assert_eq!(
            parse_cli_arguments(std::iter::empty::<&str>()),
            Err(CliParseError::MissingCommand)
        );
        assert_eq!(
            parse_cli_arguments(["cancel", "CXB-100"]),
            Err(CliParseError::UnknownCommand(String::from("cancel")))
        );
        assert_eq!(
            parse_cli_arguments(["register", "CXB-100", "Bali", "dua-kilo"]),
            Err(CliParseError::InvalidWeight(String::from("dua-kilo")))
        );
        assert_eq!(
            parse_cli_arguments(["summary", "--unknown"]),
            Err(CliParseError::UnexpectedArgument(String::from("--unknown")))
        );
    }
}

/**
Merepresentasikan satu baris entri manifes pengiriman paket CXB Parcels
yang dibentuk melalui declarative macro.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    pub tracking_code: String,
    pub destination_code: String,
    pub weight_grams: u32,
}

/**
Merepresentasikan satu tahapan pada pipeline kompilasi `rustc` beserta tanggung jawabnya.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompilerStage {
    pub stage_name: &'static str,
    pub responsibility: &'static str,
}

/**
Membangun `Vec<ManifestEntry>` secara deklaratif untuk mengurangi boilerplate
saat mendefinisikan daftar paket uji atau manifes pengiriman statis.
*/
macro_rules! parcel_manifest {
    ( $( $tracking_code:expr => $destination_code:expr, $weight_grams:expr );* $(;)? ) => {
        vec![
            $(
                ManifestEntry {
                    tracking_code: $tracking_code.to_string(),
                    destination_code: $destination_code.to_string(),
                    weight_grams: $weight_grams,
                }
            ),*
        ]
    };
}

/**
Menghasilkan fungsi lookup tabel rute hub pengiriman berdasarkan pasangan
kode rute dan nama hub pada waktu kompilasi.
*/
macro_rules! define_route_table {
    (
        $function_name:ident,
        $( $route_code:literal => $hub_name:literal ),* $(,)?
    ) => {
        /**
        Mencari nama hub distribusi CXB Parcels berdasarkan kode rute yang dibangkitkan oleh macro.
        */
        pub fn $function_name(route_code: &str) -> Option<&'static str> {
            match route_code {
                $( $route_code => Some($hub_name), )*
                _ => None,
            }
        }
    };
}

define_route_table!(
    lookup_cxb_hub,
    "JKT" => "Hub Jakarta Utama",
    "BDG" => "Hub Bandung Selatan",
    "SUB" => "Hub Surabaya Perak",
    "DPS" => "Hub Denpasar Kargo",
);

/**
Mengembalikan urutan tahapan kompilasi `rustc` dari kode sumber hingga kode mesin
untuk menjelaskan posisi macro expansion dan borrow checker.
*/
pub fn rust_compiler_pipeline() -> [CompilerStage; 6] {
    [
        CompilerStage {
            stage_name: "Lexing & Parsing",
            responsibility: "Mengubah teks sumber menjadi token dan AST",
        },
        CompilerStage {
            stage_name: "Macro Expansion",
            responsibility: "Mengekspansi `macro_rules!` dan procedural macros pada AST",
        },
        CompilerStage {
            stage_name: "HIR & Type Checking",
            responsibility: "Resolusi nama, desugaring sintaks, pemeriksaan tipe & trait",
        },
        CompilerStage {
            stage_name: "MIR & Borrow Checker",
            responsibility: "Analisis ownership, lifetime (NLL), dan keamanan memori",
        },
        CompilerStage {
            stage_name: "LLVM IR Optimization",
            responsibility: "Inlining, dead-code elimination, SIMD vectorization, LTO",
        },
        CompilerStage {
            stage_name: "Target Codegen",
            responsibility: "Menghasilkan biner native (x86_64, ARM64) atau WebAssembly",
        },
    ]
}

/**
Menjalankan demo Lectures 62–63: penggunaan macro `parcel_manifest!`,
`define_route_table!`, serta ringkasan pipeline compiler `rustc`.
*/
pub fn run_demo() {
    let manifest_entries = parcel_manifest![
        "CXB-MAC-001" => "JKT", 1_250;
        "CXB-MAC-002" => "BDG", 2_800;
        "CXB-MAC-003" => "SUB", 900;
    ];

    for manifest_entry in &manifest_entries {
        let resolved_hub =
            lookup_cxb_hub(&manifest_entry.destination_code).unwrap_or("Hub Tidak Dikenal");
        println!(
            "  [macro] {} -> {} ({}) | {}g",
            manifest_entry.tracking_code,
            manifest_entry.destination_code,
            resolved_hub,
            manifest_entry.weight_grams
        );
    }

    println!("  [rustc pipeline] Tahapan kompilasi Rust:");

    for (stage_index, compiler_stage) in rust_compiler_pipeline().iter().enumerate() {
        println!(
            "    {}. {} — {}",
            stage_index + 1,
            compiler_stage.stage_name,
            compiler_stage.responsibility
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parcel_manifest_macro_builds_expected_entries() {
        let entries = parcel_manifest![
            "CXB-T-1" => "JKT", 500;
            "CXB-T-2" => "DPS", 1_750;
        ];

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].tracking_code, "CXB-T-1");
        assert_eq!(entries[0].weight_grams, 500);
        assert_eq!(entries[1].destination_code, "DPS");
        assert_eq!(entries[1].weight_grams, 1_750);
    }

    #[test]
    fn test_define_route_table_macro_lookup() {
        assert_eq!(lookup_cxb_hub("JKT"), Some("Hub Jakarta Utama"));
        assert_eq!(lookup_cxb_hub("SUB"), Some("Hub Surabaya Perak"));
        assert_eq!(lookup_cxb_hub("UNKNOWN"), None);
    }

    #[test]
    fn test_rust_compiler_pipeline_contains_mir_borrow_checker() {
        let pipeline_stages = rust_compiler_pipeline();

        assert_eq!(pipeline_stages.len(), 6);
        assert_eq!(pipeline_stages[3].stage_name, "MIR & Borrow Checker");
    }
}

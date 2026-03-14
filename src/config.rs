use std::path::PathBuf;
use std::env;
use anyhow::{Result, Context};

pub struct Config {
    pub base_dir: PathBuf,
    pub raw_path: PathBuf,
    pub interim_path: PathBuf,
    pub processed_path: PathBuf,
    pub datos_por_dia_dir: PathBuf,
    pub reports_dir: PathBuf,
    pub figures_diarios_dir: PathBuf,
    pub figures_comparativos_dir: PathBuf,
}

impl Config {
    pub fn new() -> Result<Self> {
        // Usar CARGO_MANIFEST_DIR para ruta absoluta del proyecto
        let manifest_dir = env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| ".".to_string());
        
        let base_dir = PathBuf::from(manifest_dir);
        
        // Crear directorios (idempotente)
        std::fs::create_dir_all(base_dir.join("data/raw"))
            .context("Failed to create data/raw")?;
        std::fs::create_dir_all(base_dir.join("data/interim"))
            .context("Failed to create data/interim")?;
        std::fs::create_dir_all(base_dir.join("data/processed/datos_por_dia"))
            .context("Failed to create data/processed/datos_por_dia")?;
        std::fs::create_dir_all(base_dir.join("reports"))
            .context("Failed to create reports")?;
        std::fs::create_dir_all(base_dir.join("figures/diarios"))
            .context("Failed to create figures/diarios")?;
        std::fs::create_dir_all(base_dir.join("figures/comparativos"))
            .context("Failed to create figures/comparativos")?;
        
        Ok(Config {
            base_dir: base_dir.clone(),
            raw_path: base_dir.join("data/raw/datosbase.csv"),
            interim_path: base_dir.join("data/interim/datos_filtrados_ppm.csv"),
            processed_path: base_dir.join("data/processed/datos_limpios.csv"),
            datos_por_dia_dir: base_dir.join("data/processed/datos_por_dia"),
            reports_dir: base_dir.join("reports"),
            figures_diarios_dir: base_dir.join("figures/diarios"),
            figures_comparativos_dir: base_dir.join("figures/comparativos"),
        })
    }
    
    /// Debug: imprimir rutas
    pub fn debug_paths(&self) {
        println!("\n🔍 DEBUG - Rutas configuradas:");
        println!("   base_dir: {:?}", self.base_dir);
        println!("   raw_path: {:?}", self.raw_path);
        println!("   interim_path: {:?}", self.interim_path);
        println!("   processed_path: {:?}", self.processed_path);
        println!("   reports_dir: {:?}", self.reports_dir);
        println!("   figures_diarios_dir: {:?}", self.figures_diarios_dir);
        println!();
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new().expect("Failed to create Config")
    }
}

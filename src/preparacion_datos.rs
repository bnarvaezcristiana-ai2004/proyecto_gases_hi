use polars::prelude::*;
use std::fs::OpenOptions;
use std::io::Write;
use chrono::Local;
use crate::config::Config;
use anyhow::{Result, Context};

pub fn ejecutar(config: &Config) -> Result<()> {
    println!("📂 Cargando archivo: {:?}", config.raw_path);
    
    let df = CsvReader::from_path(&config.raw_path)
        .context("Failed to read CSV file")?
        .has_header(true)
        .finish()
        .context("Failed to parse CSV")?;
    
    println!("✅ Datos cargados: {} registros, {} columnas", df.height(), df.width());
    
    let columns_to_keep = ["created_at", "entry_id", "field2", "field4"];
    let df_filtered = df.select(&columns_to_keep)
        .context("Failed to select columns")?;
    
    println!("❌ Columnas eliminadas: {}", df.width() - df_filtered.width());
    
    let mut df_renamed = df_filtered.clone();
    df_renamed.rename("field2", "co2_ppm")
        .context("Failed to rename field2")?;
    df_renamed.rename("field4", "ch4_ppm")
        .context("Failed to rename field4")?;
    
    println!("✅ Variables renombradas: field2→co2_ppm, field4→ch4_ppm");
    
    // ✅ CORREGIDO: Usar ? para Result, luego unwrap_or para Option
    if let Ok(co2_col) = df_renamed.column("co2_ppm") {
        let min = co2_col.min::<f64>()?.unwrap_or(0.0);
        let max = co2_col.max::<f64>()?.unwrap_or(0.0);
        println!("📊 CO2 - Min: {:.2}, Max: {:.2}", min, max);
    }
    
    // Guardar
    std::fs::create_dir_all(config.interim_path.parent().unwrap())?;
    
    let mut file = std::fs::File::create(&config.interim_path)?;
    CsvWriter::new(&mut file)
        .finish(&mut df_renamed.clone())?;
    
    println!("✅ Archivo guardado: {:?}", config.interim_path);
    
    registrar_bitacora(&config.reports_dir, "Script 01 completado", &df_renamed)?;
    
    Ok(())
}

fn registrar_bitacora(
    reports_dir: &std::path::Path, 
    mensaje: &str, 
    df: &DataFrame
) -> Result<()> {
    std::fs::create_dir_all(reports_dir)?;
    
    let log_entry = format!(
        "[{}] {} - Registros: {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        mensaje,
        df.height()
    );
    
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(reports_dir.join("bitacora_limpieza.md"))?;
    
    file.write_all(log_entry.as_bytes())?;
    
    Ok(())
}
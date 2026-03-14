use anyhow::Result;

mod config;
mod preparacion_datos;
mod segmentacion_diaria;
mod graficos_diarios;
mod calculo_pendientes;
mod reporte_analitico;

fn main() -> Result<()> {
    println!("🦀 Proyecto Gases Hermetia illucens - Rust Edition\n");
    
    // Inicializar logger
    env_logger::init();
    
    // Crear configuración
    let config = config::Config::new()?;
    
    // Debug: imprimir rutas
    config.debug_paths();
    
    // Script 01: Preparación
    println!("\n=== SCRIPT 01: Preparación de datos ===");
    preparacion_datos::ejecutar(&config)?;
    
    // Script 02: Segmentación
    println!("\n=== SCRIPT 02: Segmentación diaria ===");
    segmentacion_diaria::ejecutar(&config)?;
    
    // Script 03: Gráficos
    println!("\n=== SCRIPT 03: Generación de gráficos ===");
    graficos_diarios::ejecutar(&config)?;
    
    // Script 04: Pendientes
    println!("\n=== SCRIPT 04: Cálculo de pendientes ===");
    calculo_pendientes::ejecutar(&config)?;
    
    // Script 05: Reporte
    println!("\n=== SCRIPT 05: Reporte analítico ===");
    reporte_analitico::ejecutar(&config)?;
    
    println!("\n✅ Pipeline completado exitosamente!");
    
    Ok(())
}

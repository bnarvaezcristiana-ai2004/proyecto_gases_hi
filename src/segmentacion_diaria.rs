use crate::config::Config;
use anyhow::{Result, Context};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

pub fn ejecutar(config: &Config) -> Result<()> {
    println!("📅 Script 02: Segmentación diaria");
    
    // 1. Leer archivo CSV limpio línea por línea
    // CORREGIDO: Usar interim_path en lugar de processed_path
    println!("   📂 Cargando: {:?}", config.interim_path);
    let file = File::open(&config.interim_path)
        .context("Failed to open cleaned CSV")?;
    let reader = BufReader::new(file);
    
    // 2. Agrupar líneas por fecha (extraída de created_at)
    let mut dias_map: HashMap<String, Vec<String>> = HashMap::new();
    
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.context("Failed to read line")?;
        
        // Saltar header
        if line_num == 0 {
            continue;
        }
        
        // Extraer fecha de created_at (formato: "2025-08-10T17:01:24-05:00")
        let fecha = line
            .split(',')
            .next()
            .unwrap_or("")
            .split('T')
            .next()
            .unwrap_or("");
        
        // Agrupar por día
        dias_map
            .entry(fecha.to_string())
            .or_insert_with(Vec::new)
            .push(line);
    }
    
    let dias_unicos: Vec<String> = dias_map.keys().cloned().collect();
    println!("   ✅ Registros procesados");
    println!("   📅 Días encontrados: {}", dias_unicos.len());
    
    // 3. Crear directorio de salida
    std::fs::create_dir_all(&config.datos_por_dia_dir)
        .context("Failed to create output directory")?;
    
    // 4. Para cada día, escribir nuevo CSV con tiempo relativo
    for dia in &dias_unicos {
        let lineas = &dias_map[dia];
        
        let output_path = config.datos_por_dia_dir.join(format!("{}.csv", dia));
        let mut output = File::create(&output_path)
            .context("Failed to create output file")?;
        
        // Header con columnas adicionales
        writeln!(output, "created_at,entry_id,co2_ppm,ch4_ppm,fecha,tiempo_minutos")
            .context("Failed to write header")?;
        
        // Escribir rows con tiempo relativo
        for (i, linea) in lineas.iter().enumerate() {
            let tiempo_min = i as f64 * 0.5;
            writeln!(output, "{},{},{:.2}", linea, dia, tiempo_min)
                .context("Failed to write row")?;
        }
        
        println!("   ✅ Guardado: {} ({} registros)", dia, lineas.len());
    }
    
    println!("   🎯 Segmentación completada");
    Ok(())
}

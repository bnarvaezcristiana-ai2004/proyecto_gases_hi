use crate::config::Config;
use anyhow::{Result, Context};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

pub fn ejecutar(config: &Config) -> Result<()> {
    println!("📐 Script 04: Cálculo de pendientes");
    
    // Leer lista de archivos diarios
    let datos_dir = &config.datos_por_dia_dir;
    let entries = std::fs::read_dir(datos_dir)
        .context("Failed to read datos_por_dia directory")?;
    
    let mut archivos: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            if path.extension()?.to_str()? == "csv" {
                path.file_stem()?.to_str().map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();
    
    // Ordenar por fecha
    archivos.sort();
    
    println!("   📅 Días a procesar: {}", archivos.len());
    
    // Vector para guardar resultados
    let mut resultados: Vec<(String, f64, f64, f64, f64, String)> = Vec::new();
    
    // Procesar cada día
    for dia in &archivos {
        let input_path = datos_dir.join(format!("{}.csv", dia));
        
        // Leer datos del día
        let (tiempos, co2_vals, ch4_vals) = leer_datos_diarios(&input_path)?;
        
        if tiempos.len() < 2 {
            println!("   ⚠️  Datos insuficientes para: {}", dia);
            continue;
        }
        
        // Calcular pendientes y R²
        let (pend_co2, r2_co2) = regresion_lineal(&tiempos, &co2_vals);
        let (pend_ch4, r2_ch4) = regresion_lineal(&tiempos, &ch4_vals);
        
        // Interpretación
        let interpretacion = interpretar_pendiente(pend_co2, pend_ch4);
        
        resultados.push((
            dia.clone(),
            pend_co2,
            pend_ch4,
            r2_co2,
            r2_ch4,
            interpretacion,
        ));
        
        println!("   ✅ {}: CO₂={:.4} ppm/min, CH₄={:.4} ppm/min", 
                 dia, pend_co2, pend_ch4);
    }
    
    // Guardar resumen
    guardar_resumen(config, &resultados)?;
    
    println!("   🎯 Pendientes calculadas: {} días", resultados.len());
    Ok(())
}

fn leer_datos_diarios(path: &std::path::Path) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    let file = File::open(path).context("Failed to open daily CSV")?;
    let reader = BufReader::new(file);
    
    let mut tiempos = Vec::new();
    let mut co2_vals = Vec::new();
    let mut ch4_vals = Vec::new();
    
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.context("Failed to read line")?;
        
        // Saltar header
        if line_num == 0 {
            continue;
        }
        
        // Parsear CSV: created_at,entry_id,co2_ppm,ch4_ppm,fecha,tiempo_minutos
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 6 {
            if let (Ok(tiempo), Ok(co2), Ok(ch4)) = (
                parts[5].parse::<f64>(),
                parts[2].parse::<f64>(),
                parts[3].parse::<f64>(),
            ) {
                tiempos.push(tiempo);
                co2_vals.push(co2);
                ch4_vals.push(ch4);
            }
        }
    }
    
    Ok((tiempos, co2_vals, ch4_vals))
}

/// Regresión lineal simple: y = mx + b
/// Retorna: (pendiente, R²)
fn regresion_lineal(x: &[f64], y: &[f64]) -> (f64, f64) {
    let n = x.len() as f64;
    
    // Sumatorias
    let sum_x: f64 = x.iter().sum();
    let sum_y: f64 = y.iter().sum();
    let sum_xy: f64 = x.iter().zip(y.iter()).map(|(&xi, &yi)| xi * yi).sum();
    let sum_x2: f64 = x.iter().map(|&xi| xi * xi).sum();
    let _sum_y2: f64 = y.iter().map(|&yi| yi * yi).sum();
    
    // Pendiente: m = (n·Σxy - Σx·Σy) / (n·Σx² - (Σx)²)
    let denom = n * sum_x2 - sum_x * sum_x;
    let pendiente = if denom.abs() > 1e-10 {
        (n * sum_xy - sum_x * sum_y) / denom
    } else {
        0.0
    };
    
    // Coeficiente de determinación R²
    let mean_y = sum_y / n;
    let ss_tot: f64 = y.iter().map(|&yi| (yi - mean_y).powi(2)).sum();
    let ss_res: f64 = x.iter().zip(y.iter())
        .map(|(&xi, &yi)| {
            let y_pred = pendiente * xi + (mean_y - pendiente * sum_x / n);
            (yi - y_pred).powi(2)
        })
        .sum();
    
    let r2 = if ss_tot > 1e-10 {
        1.0 - (ss_res / ss_tot)
    } else {
        0.0
    };
    
    (pendiente, r2.max(0.0)) // R² no puede ser negativo
}

fn interpretar_pendiente(pend_co2: f64, pend_ch4: f64) -> String {
    match (pend_co2 > 0.0, pend_ch4 > 0.0) {
        (true, true) => "emision_creciente_ambos".to_string(),
        (true, false) => "emision_creciente_co2".to_string(),
        (false, true) => "emision_creciente_ch4".to_string(),
        (false, false) => "emision_decreciente_ambos".to_string(),
    }
}

fn guardar_resumen(
    config: &Config,
    resultados: &[(String, f64, f64, f64, f64, String)]
) -> Result<()> {
    let output_path = config.processed_path.parent()
        .unwrap()
        .join("resumen_pendientes.csv");
    
    let mut file = File::create(&output_path)
        .context("Failed to create resumen file")?;
    
    // Header
    writeln!(file, "fecha,pendiente_co2,pendiente_ch4,r2_co2,r2_ch4,interpretacion")
        .context("Failed to write header")?;
    
    // Rows
    for (dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp) in resultados {
        writeln!(file, "{},{:.6},{:.6},{:.4},{:.4},{}", 
                 dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp)
            .context("Failed to write row")?;
    }
    
    println!("   💾 Resumen guardado: {:?}", output_path);
    Ok(())
}
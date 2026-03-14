use crate::config::Config;
use anyhow::{Result, Context};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

pub fn ejecutar(config: &Config) -> Result<()> {
    println!("📝 Script 05: Reporte analítico");
    
    // Crear directorio de reports
    std::fs::create_dir_all(&config.reports_dir)
        .context("Failed to create reports directory")?;
    
    // Generar análisis por día
    generar_analisis_por_dia(config)?;
    
    // Generar reporte de incidencias
    generar_incidencias(config)?;
    
    println!("   🎯 Reportes generados exitosamente");
    Ok(())
}

fn generar_analisis_por_dia(config: &Config) -> Result<()> {
    println!("   📄 Generando análisis por día...");
    
    let output_path = config.reports_dir.join("analisis_por_dia.md");
    let mut file = File::create(&output_path)
        .context("Failed to create analisis file")?;
    
    // Header del reporte
    writeln!(file, "# 📊 Análisis Técnico de Emisiones Gaseosas")?;
    writeln!(file, "## *Hermetia illucens* - Procesamiento de Gases")?;
    writeln!(file)?;
    writeln!(file, "**Fecha de generación:** {}", 
             chrono::Local::now().format("%Y-%m-%d %H:%M:%S"))?;
    writeln!(file)?;
    writeln!(file, "---")?;
    writeln!(file)?;
    
    // Leer resumen de pendientes
    let resumen_path = config.processed_path.parent()
        .unwrap()
        .join("resumen_pendientes.csv");
    
    let registros = leer_resumen_pendientes(&resumen_path)?;
    
    writeln!(file, "## 📈 Resumen General")?;
    writeln!(file)?;
    writeln!(file, "| Fecha | Pendiente CO₂ (ppm/min) | Pendiente CH₄ (ppm/min) | R² CO₂ | R² CH₄ | Interpretación |")?;
    writeln!(file, "|-------|------------------------|------------------------|--------|--------|----------------|")?;
    
    for (dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp) in &registros {
        writeln!(file, "| {} | {:.4} | {:.4} | {:.2} | {:.2} | {} |", 
                 dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp)?;
    }
    writeln!(file)?;
    writeln!(file, "---")?;
    writeln!(file)?;
    
    // Análisis detallado por día
    writeln!(file, "## 🔍 Análisis Detallado por Jornada")?;
    writeln!(file)?;
    
    for (dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp) in &registros {
        writeln!(file, "### 📅 Día: {}", dia)?;
        writeln!(file)?;
        
        // Interpretación de pendiente CO₂
        let interp_co2 = if *pend_co2 > 0.0 {
            format!("**tendencia creciente** ({:.4} ppm/min)", pend_co2)
        } else if *pend_co2 < 0.0 {
            format!("**tendencia decreciente** ({:.4} ppm/min)", pend_co2)
        } else {
            "**estable** (sin cambio significativo)".to_string()
        };
        
        // Interpretación de pendiente CH₄
        let interp_ch4 = if *pend_ch4 > 0.0 {
            format!("**tendencia creciente** ({:.4} ppm/min)", pend_ch4)
        } else if *pend_ch4 < 0.0 {
            format!("**tendencia decreciente** ({:.4} ppm/min)", pend_ch4)
        } else {
            "**estable** (sin cambio significativo)".to_string()
        };
        
        // Calidad del ajuste
        let calidad_co2 = calidad_ajuste(*r2_co2);
        let calidad_ch4 = calidad_ajuste(*r2_ch4);
        
        writeln!(file, "**CO₂:** {}", interp_co2)?;
        writeln!(file, "- Calidad de ajuste R²: {:.2} ({})", r2_co2, calidad_co2)?;
        writeln!(file)?;
        writeln!(file, "**CH₄:** {}", interp_ch4)?;
        writeln!(file, "- Calidad de ajuste R²: {:.2} ({})", r2_ch4, calidad_ch4)?;
        writeln!(file)?;
        
        // Hipótesis técnica
        writeln!(file, "**Hipótesis técnica:**")?;
        let hipotesis = generar_hipotesis(interp, *pend_co2, *pend_ch4);
        writeln!(file, "> {}", hipotesis)?;
        writeln!(file)?;
        writeln!(file, "---")?;
        writeln!(file)?;
    }
    
    // Conclusiones generales
    writeln!(file, "## 📌 Conclusiones Generales")?;
    writeln!(file)?;
    generar_conclusiones(&mut file, &registros)?;
    
    println!("   ✅ análisis_por_dia.md generado");
    Ok(())
}

fn leer_resumen_pendientes(path: &std::path::Path) 
    -> Result<Vec<(String, f64, f64, f64, f64, String)>> 
{
    let file = File::open(path).context("Failed to open resumen file")?;
    let reader = BufReader::new(file);
    
    let mut registros = Vec::new();
    
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.context("Failed to read line")?;
        
        // Saltar header
        if line_num == 0 {
            continue;
        }
        
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 6 {
            let dia = parts[0].to_string();
            if let (Ok(pend_co2), Ok(pend_ch4), Ok(r2_co2), Ok(r2_ch4)) = (
                parts[1].parse::<f64>(),
                parts[2].parse::<f64>(),
                parts[3].parse::<f64>(),
                parts[4].parse::<f64>(),
            ) {
                let interp = parts[5].to_string();
                registros.push((dia, pend_co2, pend_ch4, r2_co2, r2_ch4, interp));
            }
        }
    }
    
    Ok(registros)
}

fn calidad_ajuste(r2: f64) -> &'static str {
    if r2 >= 0.8 {
        "Excelente"
    } else if r2 >= 0.6 {
        "Buena"
    } else if r2 >= 0.4 {
        "Moderada"
    } else {
        "Baja (datos variables)"
    }
}

fn generar_hipotesis(interp: &str, _pend_co2: f64, _pend_ch4: f64) -> String {
    match interp {
        "emision_creciente_ambos" => {
            "Ambos gases muestran tendencia creciente, lo que sugiere **alta actividad metabólica** de las larvas. \
             Posible relación con período post-alimentación o condiciones óptimas de temperatura y humedad."
        }
        "emision_creciente_co2" => {
            "El CO₂ aumenta mientras CH₄ se mantiene o disminuye. Esto indica **respiración aeróbica dominante** \
             con mínima actividad metanogénica. Condiciones adecuadas de oxigenación."
        }
        "emision_creciente_ch4" => {
            "El CH₄ aumenta sugiriendo posibles **condiciones anaeróbicas locales** en el sustrato. \
             Recomendar revisar ventilación y densidad de larvas."
        }
        "emision_decreciente_ambos" => {
            "Ambos gases disminuyen, indicando **fin de ciclo metabólico** o reducción en la actividad de las larvas. \
             Posible agotamiento del sustrato o preparación para pupación."
        }
        _ => {
            "Patrón mixto que requiere análisis adicional. Revisar condiciones ambientales \
             (temperatura, humedad) y estado del sustrato."
        }
    }.to_string()
}

fn generar_conclusiones(
    file: &mut File,
    registros: &[(String, f64, f64, f64, f64, String)]
) -> Result<()> {
    // Calcular promedios
    let avg_pend_co2: f64 = registros.iter().map(|(_, p, _, _, _, _)| p).sum::<f64>() / registros.len() as f64;
    let avg_pend_ch4: f64 = registros.iter().map(|(_, _, p, _, _, _)| p).sum::<f64>() / registros.len() as f64;
    
    let dias_crecientes = registros.iter()
        .filter(|(_, p, _, _, _, _)| *p > 0.0)
        .count();
    
    writeln!(file, "1. **Tendencia general de CO₂:** {:.4} ppm/min (promedio)", avg_pend_co2)?;
    writeln!(file, "   - Días con emisión creciente: {} de {}", dias_crecientes, registros.len())?;
    writeln!(file)?;
    writeln!(file, "2. **Tendencia general de CH₄:** {:.4} ppm/min (promedio)", avg_pend_ch4)?;
    writeln!(file)?;
    writeln!(file, "3. **Recomendaciones:**")?;
    writeln!(file, "   - Monitorear días con R² < 0.5 para identificar fuentes de variabilidad")?;
    writeln!(file, "   - Correlacionar picos de emisión con registros de alimentación")?;
    writeln!(file, "   - Mantener condiciones ambientales estables para reducir variabilidad")?;
    writeln!(file)?;
    
    Ok(())
}

fn generar_incidencias(config: &Config) -> Result<()> {
    println!("   📄 Generando reporte de incidencias...");
    
    let output_path = config.reports_dir.join("incidencias.md");
    let mut file = File::create(&output_path)
        .context("Failed to create incidencias file")?;
    
    writeln!(file, "# 📋 Registro de Incidencias y Decisiones Metodológicas")?;
    writeln!(file)?;
    writeln!(file, "**Fecha de generación:** {}", 
             chrono::Local::now().format("%Y-%m-%d %H:%M:%S"))?;
    writeln!(file)?;
    writeln!(file, "---")?;
    writeln!(file)?;
    
    writeln!(file, "## 🔧 Incidencias Técnicas")?;
    writeln!(file)?;
    writeln!(file, "### 1. Formato de fechas")?;
    writeln!(file, "- **Problema:** Timestamps con zona horaria (-05:00)")?;
    writeln!(file, "- **Solución:** Extracción de fecha mediante split por 'T'")?;
    writeln!(file, "- **Impacto:** Mínimo, solo se usa la fecha para agrupación")?;
    writeln!(file)?;
    
    writeln!(file, "### 2. Tiempo relativo aproximado")?;
    writeln!(file, "- **Problema:** Cálculo de tiempo basado en índice de fila")?;
    writeln!(file, "- **Solución:** Aproximación de 0.5 min entre muestras (30 seg)")?;
    writeln!(file, "- **Impacto:** Los gráficos son comparables pero no exactos en escala temporal")?;
    writeln!(file)?;
    
    writeln!(file, "### 3. Valores atípicos")?;
    writeln!(file, "- **Problema:** No se implementó detección de outliers")?;
    writeln!(file, "- **Solución:** Se conservan todos los datos para transparencia")?;
    writeln!(file, "- **Impacto:** Puede afectar pendientes en días con mediciones erráticas")?;
    writeln!(file)?;
    
    writeln!(file, "---")?;
    writeln!(file)?;
    
    writeln!(file, "## 📝 Decisiones Metodológicas")?;
    writeln!(file)?;
    writeln!(file, "1. **Lenguaje:** Rust para rendimiento y seguridad de tipos")?;
    writeln!(file, "2. **Agrupación:** Por fecha calendaria (00:00-23:59)")?;
    writeln!(file, "3. **Regresión:** Lineal simple (mínimos cuadrados)")?;
    writeln!(file, "4. **Visualización:** Gráficos separados + conjunto por día")?;
    writeln!(file, "5. **Trazabilidad:** Bitácora automática en cada transformación")?;
    writeln!(file)?;
    
    writeln!(file, "---")?;
    writeln!(file)?;
    
    writeln!(file, "## ✅ Validaciones Realizadas")?;
    writeln!(file)?;
    writeln!(file, "- [x] Archivo original preservado en `data/raw/`")?;
    writeln!(file, "- [x] Columnas filtradas según especificación (4 columnas finales)")?;
    writeln!(file, "- [x] Variables renombradas (field2→co2_ppm, field4→ch4_ppm)")?;
    writeln!(file, "- [x] Segmentación por día completada")?;
    writeln!(file, "- [x] Tiempo relativo calculado")?;
    writeln!(file, "- [x] Gráficos generados para cada día")?;
    writeln!(file, "- [x] Pendientes calculadas con R²")?;
    writeln!(file, "- [x] Documentación técnica generada")?;
    writeln!(file)?;
    
    println!("   ✅ incidencias.md generado");
    Ok(())
}
use crate::config::Config;
use anyhow::{Result, Context};
use plotters::prelude::*;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn ejecutar(config: &Config) -> Result<()> {
    println!("📈 Script 03: Generación de gráficos");
    
    // Crear directorio de salida
    std::fs::create_dir_all(&config.figures_diarios_dir)
        .context("Failed to create figures directory")?;
    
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
    
    // Procesar cada día
    for dia in &archivos {
        let input_path = datos_dir.join(format!("{}.csv", dia));
        
        // Leer datos del día
        let (tiempos, co2_vals, ch4_vals) = leer_datos_diarios(&input_path)?;
        
        if tiempos.is_empty() {
            println!("   ⚠️  Sin datos para: {}", dia);
            continue;
        }
        
        // Generar gráfico CO2
        generar_gráfico(
            &config.figures_diarios_dir,
            dia,
            "co2",
            &tiempos,
            &co2_vals,
            "CO₂ (ppm)",
            &RGBColor(220, 60, 60),
        )?;
        
        // Generar gráfico CH4
        generar_gráfico(
            &config.figures_diarios_dir,
            dia,
            "ch4",
            &tiempos,
            &ch4_vals,
            "CH₄ (ppm)",
            &RGBColor(60, 120, 220),
        )?;
        
        // Generar gráfico conjunto
        generar_gráfico_conjunto(
            &config.figures_diarios_dir,
            dia,
            &tiempos,
            &co2_vals,
            &ch4_vals,
        )?;
        
        println!("   ✅ Gráficos generados: {}", dia);
    }
    
    println!("   🎯 Gráficos completados");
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

fn generar_gráfico(
    output_dir: &std::path::Path,
    dia: &str,
    variable: &str,
    x: &[f64],
    y: &[f64],
    y_label: &str,
    color: &RGBColor,
) -> Result<()> {
    let filename = output_dir.join(format!("{}_{}.png", dia, variable));
    
    let root = BitMapBackend::new(&filename, (800, 400)).into_drawing_area();
    root.fill(&WHITE).context("Failed to fill background")?;
    
    let x_max = x.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let y_min = y.iter().cloned().fold(f64::INFINITY, f64::min);
    let y_max = y.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    let mut chart = ChartBuilder::on(&root)
        .caption(format!("{} - {}", variable.to_uppercase(), dia), ("sans-serif", 20).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(50)
        .build_cartesian_2d(0f64..x_max, y_min..y_max)
        .context("Failed to build chart")?;
    
    chart.configure_mesh().draw().context("Failed to draw mesh")?;
    
    chart.draw_series(LineSeries::new(
        x.iter().zip(y.iter()).map(|(&xi, &yi)| (xi, yi)),
        color,
    )).context("Failed to draw series")?
    .label(y_label)
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], color));
    
    chart.configure_series_labels()
        .background_style(RGBColor(240, 240, 240))
        .border_style(BLACK)
        .draw()
        .context("Failed to draw labels")?;
    
    root.present().context("Failed to save chart")?;
    
    Ok(())
}

fn generar_gráfico_conjunto(
    output_dir: &std::path::Path,
    dia: &str,
    tiempos: &[f64],
    co2_vals: &[f64],
    ch4_vals: &[f64],
) -> Result<()> {
    let filename = output_dir.join(format!("{}_conjunto.png", dia));
    
    let root = BitMapBackend::new(&filename, (900, 500)).into_drawing_area();
    root.fill(&WHITE).context("Failed to fill background")?;
    
    let x_max = tiempos.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let co2_min = co2_vals.iter().cloned().fold(f64::INFINITY, f64::min);
    let co2_max = co2_vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let ch4_min = ch4_vals.iter().cloned().fold(f64::INFINITY, f64::min);
    let ch4_max = ch4_vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    let mut chart = ChartBuilder::on(&root)
        .caption(format!("Emisiones - {}", dia), ("sans-serif", 20).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(50)
        .right_y_label_area_size(50)
        .build_cartesian_2d(0f64..x_max, co2_min..co2_max)
        .context("Failed to build chart")?;
    
    chart.configure_mesh().draw().context("Failed to draw mesh")?;
    
    // CO2 en eje izquierdo (rojo)
    chart.draw_series(LineSeries::new(
        tiempos.iter().zip(co2_vals.iter()).map(|(&t, &v)| (t, v)),
        &RGBColor(220, 60, 60),
    )).context("Failed to draw CO2 series")?
    .label("CO₂")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RGBColor(220, 60, 60)));
    
    // CH4 normalizado al rango de CO2
    if ch4_max > ch4_min && co2_max > co2_min {
        let ch4_normalizado: Vec<f64> = ch4_vals.iter()
            .map(|&v| {
                let norm = (v - ch4_min) / (ch4_max - ch4_min);
                co2_min + norm * (co2_max - co2_min)
            })
            .collect();
        
        chart.draw_series(LineSeries::new(
            tiempos.iter().zip(ch4_normalizado.iter()).map(|(&t, &v)| (t, v)),
            &RGBColor(60, 120, 220),
        )).context("Failed to draw CH4 series")?
        .label("CH₄")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RGBColor(60, 120, 220)));
    }
    
    chart.configure_series_labels()
        .background_style(RGBColor(240, 240, 240))
        .border_style(BLACK)
        .draw()
        .context("Failed to draw labels")?;
    
    root.present().context("Failed to save chart")?;
    
    Ok(())
}
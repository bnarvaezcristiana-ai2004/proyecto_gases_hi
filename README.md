# 🦀 Proyecto Gases Hermetia illucens

Pipeline en **Rust** para análisis temporal de emisiones de CO₂ y CH₄ en larvas de *Hermetia illucens*.

## 📖 Descripción

Procesamiento de 3857 registros de emisiones gaseosas en 10 jornadas experimentales.

## ✨ Características

- 3857 registros procesados en 10 días
- Segmentación diaria con tiempo relativo
- 30+ gráficos PNG generados automáticamente
- Cálculo de pendientes (tasas de emisión ppm/min)
- Reportes técnicos en Markdown

## 🛠️ Tecnologías

- Rust (lenguaje principal)
- Polars (procesamiento de datos)
- Plotters (gráficos)
- Anyhow (manejo de errores)

## 🚀 Uso

    cd proyecto_gases_hi_rust
    cargo build --release
    cargo run --release

## 📁 Estructura

    proyecto_gases_hi_rust/
    ├── src/ (6 scripts .rs)
    ├── data/ (raw, interim, processed)
    ├── figures/diarios/ (30 PNG)
    ├── reports/ (bitácora, análisis, incidencias)
    ├── Cargo.toml
    └── README.md

## 📊 Resultados

- **Días procesados:** 10
- **Gráficos generados:** 30
- **Pendientes calculadas:** CO₂ y CH₄ por día

## 👤 Autor

Cristian Bravo Narváez
GitHub: @bnarvaezcristiana-ai2004

## 📅 Fecha

Marzo 2026

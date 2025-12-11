use colored::Colorize;
use std::env;
use std::fs;
use std::process;
use std::sync::mpsc;
use std::thread;

const PANEL_WIDTH: usize = 100;
const MAX_LINEAS_MOSTRADAS: usize = 10000;

enum FileResult {
    Ok {
        archivo: String,
        coincidencias: Vec<(usize, String)>, 
        total: usize,                        
        truncado: bool,                      
    },
    Err {
        mensaje: String,
    },
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "Uy no perrito muy bruto, pidame las cosas asi: pillese <chismesito> <archivo1> [archivo2 ...]"
        );
        eprintln!("Asi vea, sencillo el comando: pillese python texto1.txt texto2.txt");
        process::exit(1);
    }

    let chismesito = args[1].clone();

    // Manejo del input para solo un archivo
    if args.len() == 3 {
        let archivo = args[2].clone();

        let contenido = fs::read_to_string(&archivo).unwrap_or_else(|err| {
            eprintln!(
                "Mano, ese supuesto archivo '{archivo}' o no existe o no le puedo sacar el chisme: {err}"
            );
            eprintln!("En otras palabras, revise bien el nombre del archivo o la ruta.");
            process::exit(1);
        });

        let coincidencias = collect_matches(&contenido, &chismesito);

        if coincidencias.is_empty() {
            print_no_results(&chismesito, &archivo);
        } else {
            print_matches_single(&coincidencias, &chismesito, &archivo);
        }

        return;
    }

    // Varios archivos
    let archivos: Vec<String> = args[2..].to_vec();
    let total_archivos = archivos.len();
    let (tx, rx) = mpsc::channel::<FileResult>();

    // Se crea un hilo por archivo
    for archivo in archivos.into_iter() {
        let tx = tx.clone();
        let chisme_clone = chismesito.clone();

        thread::spawn(move || {
            let resultado = match fs::read_to_string(&archivo) {
                Ok(contenido) => {
                    let coincidencias_completas = collect_matches(&contenido, &chisme_clone);
                    let total = coincidencias_completas.len();

                    let truncado = total > MAX_LINEAS_MOSTRADAS;
                    let coincidencias_mostradas: Vec<(usize, String)> = if truncado {
                        coincidencias_completas
                            .into_iter()
                            .take(MAX_LINEAS_MOSTRADAS)
                            .collect()
                    } else {
                        coincidencias_completas
                    };

                    FileResult::Ok {
                        archivo,
                        coincidencias: coincidencias_mostradas,
                        total,
                        truncado,
                    }
                }
                Err(err) => {
                    let mensaje = format!(
                        "Mano, ese supuesto archivo '{}' o no existe o no le puedo sacar el chisme: {}\n\
                         En otras palabras, revise bien el nombre del archivo o la ruta.",
                        archivo, err
                    );
                    FileResult::Err { mensaje }
                }
            };

            tx.send(resultado)
                .expect("No se pudo enviar el resultado por el canal");
        });
    }

    drop(tx); 

    //resumen resultados varios archivos xd
    let mut total_global = 0usize;
    let mut resumen_por_archivo: Vec<(String, usize)> = Vec::new();

    for _ in 0..total_archivos {
        let resultado = rx.recv().expect("El canal se cerró inesperadamente");

        match resultado {
            FileResult::Ok {
                archivo,
                coincidencias,
                total,
                truncado,
            } => {
                if total == 0 {
                    print_no_results(&chismesito, &archivo);
                } else {
                    print_matches_multi(&coincidencias, &chismesito, &archivo, total, truncado);
                }
                total_global += total;
                resumen_por_archivo.push((archivo, total));
            }
            FileResult::Err { mensaje } => {
                println!("\n{}", "=".repeat(PANEL_WIDTH));
                eprintln!("{}", mensaje.red().bold());
                println!("{}", "=".repeat(PANEL_WIDTH));
            }
        }
    }
;
    print_resumen_global(&chismesito, total_global, &resumen_por_archivo);
}

fn collect_matches(texto: &str, palabra: &str) -> Vec<(usize, String)> {
    let resaltado = palabra.bold().bright_yellow().to_string();

    texto
        .lines()
        .enumerate()
        .filter_map(|(indice, linea)| {
            if linea.contains(palabra) {
                let linea_resaltada = linea.replace(palabra, &resaltado);
                Some((indice + 1, linea_resaltada))
            } else {
                None
            }
        })
        .collect()
}

// Proceso para mostrar resultados de un solo archivo

fn print_matches_single(resultados: &[(usize, String)], palabra: &str, archivo: &str) {
    let border = "=".repeat(PANEL_WIDTH);
    let encabezado = format!(
        " La super tabla toda bonita donde se ve cuantas veces\n \
         aparece '{}' en '{}' ",
        palabra, archivo
    );

    println!("\n{}", border);
    println!("{}", encabezado.cyan().bold());
    println!("{}", border);

    for (linea_numero, linea) in resultados {
        println!(
            "{} {}",
            format!("Linea {:>4}:", linea_numero).green().bold(),
            linea
        );
    }

    println!("{}", border);
    println!(
        "{}",
        format!(
            "Perro vea, le encontre {} línea(s) con '{}' :D. Soy re util, no? :D",
            resultados.len(),
            palabra
        )
        .bright_green()
        .bold()
    );
}

// Proceso para mostrar resultados de varios archivos daaa

fn print_matches_multi(
    resultados: &[(usize, String)],
    palabra: &str,
    archivo: &str,
    total: usize,
    truncado: bool,
) {
    let border = "=".repeat(PANEL_WIDTH);
    let encabezado = format!(
        " Donde aparece '{}' en '{}' (mostrando hasta {} de {} coincidencia(s)) ",
        palabra,
        archivo,
        MAX_LINEAS_MOSTRADAS,
        total
    );

    println!("\n{}", border);
    println!("{}", encabezado.cyan().bold());
    println!("{}", border);

    for (linea_numero, linea) in resultados {
        println!(
            "{} {}",
            format!("Linea {:>4}:", linea_numero).green().bold(),
            linea
        );
    }

    if truncado {
        println!(
            "{}",
            format!(
                "\nOjo perro: hay más líneas con '{}' en '{}', pero solo te mostré las primeras {}.",
                palabra, archivo, MAX_LINEAS_MOSTRADAS
            )
            .bright_yellow()
            .bold()
        );
    }

    println!("{}", border);
    println!(
        "{}",
        format!(
            "Perro vea, en '{}' le encontré {} línea(s) con '{}' :D",
            archivo, total, palabra
        )
        .bright_green()
        .bold()
    );
}

fn print_no_results(palabra: &str, archivo: &str) {
    let border = "=".repeat(PANEL_WIDTH);

    println!("\n{}", border);
    eprintln!(
        "Manito, no hay nada con '{}' en '{}'. le recomiendo que me trate con la mínima seriedad >:(",
        palabra, archivo
    );
    println!("{}", border);
}

fn print_resumen_global(palabra: &str, total_global: usize, resumen: &[(String, usize)]) {
    let border = "=".repeat(PANEL_WIDTH);
    println!("\n{}", border);
    println!("{}", "RESUMEN GLOBAL DEL CHISME".magenta().bold());
    println!("{}", border);

    if resumen.is_empty() {
        println!(
            "{}",
            "Ni un solo archivo analizado, algo raro pasó por ahí..."
                .bright_yellow()
                .bold()
        );
        return;
    }

    for (archivo, total) in resumen {
        if *total > 0 {
            println!(
                "{}",
                format!("'{}' → {} coincidencia(s) con '{}'", archivo, total, palabra)
                    .bright_cyan()
            );
        } else {
            println!(
                "{}",
                format!("'{}' → 0 coincidencias con '{}'", archivo, palabra)
                    .bright_black()
            );
        }
    }

    println!("{}", "-".repeat(PANEL_WIDTH));
    println!(
        "{}",
        format!(
            "En total encontré {} coincidencia(s) con '{}' entre todos los archivos.",
            total_global, palabra
        )
        .bright_green()
        .bold()
    );
    println!("{}", border);
}

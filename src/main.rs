#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod alumno;
mod calculos;

use alumno::Alumno;
use calculos::mejor_alumno;

use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

fn actualizar_tabla(app: &MainWindow, alumnos_vec: &[Alumno]) {
    let modelo_filas = Rc::new(VecModel::<FilaAlumno>::default());

    for alumno in alumnos_vec {
        let mut notas_ui = vec![String::new(); 11];
        for i in 0..11 {
            if let Some(nota) = alumno.notas.get(i) {
                notas_ui[i] = format!("{:.1}", nota);
            } else {
                notas_ui[i] = "".to_string();
            }
        }

        let notas_model: Vec<slint::SharedString> =
            notas_ui.into_iter().map(|s| s.into()).collect();

        let fila = FilaAlumno {
            nombre: alumno.nombre.as_str().into(),
            notas: ModelRc::from(Rc::new(VecModel::from(notas_model))),
            promedio: format!("{:.2}", alumno.promedio).as_str().into(),
            desviacion: format!("{:.2}", alumno.desviacion_media).as_str().into(),
        };

        modelo_filas.push(fila);
    }

    app.set_alumnos(ModelRc::from(modelo_filas));
}

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let alumnos: Rc<RefCell<Vec<Alumno>>> = Rc::new(RefCell::new(Vec::new()));

    {
        let alumnos = alumnos.clone();
        let app_weak = app.as_weak();

        app.on_agregar_alumno(move || {
            let app = app_weak.unwrap();
            let nombre = app.get_nombre_alumno();

            if nombre.is_empty() {
                return;
            }

            let alumno = Alumno::nuevo(nombre.to_string(), vec![0.0; 11]);

            let mut lista = alumnos.borrow_mut();
            lista.push(alumno);

            actualizar_tabla(&app, &lista);
            app.set_nombre_alumno("".into());
        });
    }

    {
        let alumnos = alumnos.clone();
        let app_weak = app.as_weak();

        app.on_nota_editada(move |idx_alumno, idx_nota, nuevo_texto| {
            let app = app_weak.unwrap();
            let idx_alumno = idx_alumno as usize;
            let idx_nota = idx_nota as usize;

            let mut lista = alumnos.borrow_mut();
            let Some(alumno) = lista.get_mut(idx_alumno) else {
                return;
            };

            let nueva_nota = match nuevo_texto.parse::<f64>() {
                Ok(n) if !nuevo_texto.is_empty() => n.clamp(1.0, 7.0),
                _ => 0.0,
            };

            let Some(nota_actual) = alumno.notas.get_mut(idx_nota) else {
                return;
            };
            *nota_actual = nueva_nota;
            alumno.calcular();

            let modelo_alumnos_ui = app.get_alumnos();
            if let Some(mut fila_ui) = modelo_alumnos_ui.row_data(idx_alumno) {
                fila_ui.promedio = format!("{:.2}", alumno.promedio).into();
                fila_ui.desviacion = format!("{:.2}", alumno.desviacion_media).into();

                fila_ui
                    .notas
                    .set_row_data(idx_nota, format!("{:.1}", nueva_nota).into());

                modelo_alumnos_ui.set_row_data(idx_alumno, fila_ui);
            }
        });
    }

    {
        let alumnos = alumnos.clone();
        let app_weak = app.as_weak();

        app.on_calcular(move || {
            let app = app_weak.unwrap();
            let lista = alumnos.borrow();

            if let Some(mejor) = mejor_alumno(&lista) {
                let resultado = format!(
                    "Mejor alumno: {}\n\
                     Promedio: {:.2}\n\
                     Desviación media: {:.2}\n\
                     Total de alumnos: {}",
                    mejor.nombre,
                    mejor.promedio,
                    mejor.desviacion_media,
                    lista.len()
                );
                app.set_resultado(resultado.into());
            } else {
                app.set_resultado("No hay alumnos registrados".into());
            }
        });
    }

    {
        let alumnos = alumnos.clone();
        let app_weak = app.as_weak();

        app.on_eliminar_alumno(move || {
            let app = app_weak.unwrap();
            let mut lista = alumnos.borrow_mut();

            if !lista.is_empty() {
                lista.pop();
                actualizar_tabla(&app, &lista);
            }
        });
    }

    app.run()
}

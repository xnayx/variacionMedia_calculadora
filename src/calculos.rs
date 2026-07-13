use crate::alumno::Alumno;

pub fn mejor_alumno(alumnos: &[Alumno]) -> Option<&Alumno> {
    if alumnos.is_empty() {
        return None;
    }

    let mut mejor = &alumnos[0];

    for alumno in alumnos.iter().skip(1) {
        if alumno.promedio > mejor.promedio {
            mejor = alumno;
        } 
        else if (alumno.promedio - mejor.promedio).abs() < f64::EPSILON 
            && alumno.desviacion_media < mejor.desviacion_media 
        {
            mejor = alumno;
        }
    }

    Some(mejor)
}
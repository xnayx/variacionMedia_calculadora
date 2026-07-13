#[derive(Clone)]

pub struct Alumno {
    pub nombre: String,
    pub notas: Vec<f64>,
    pub promedio: f64,
    pub desviacion_media: f64,
}

impl Alumno {
    pub fn nuevo(nombre: String, notas: Vec<f64>) -> Self {
        let mut alumno = Alumno {
            nombre,
            notas,
            promedio: 0.0,
            desviacion_media: 0.0,
        };

        alumno.calcular();
        alumno
    }

    pub fn calcular(&mut self) {
        let validas: Vec<f64> = self.notas.iter().copied().filter(|&n| n != 0.0).collect();

        if validas.is_empty() {
            self.promedio = 0.0;
            self.desviacion_media = 0.0;
            return;
        }

        let promedio = validas.iter().sum::<f64>() / validas.len() as f64;
        let desviacion_media = validas
            .iter()
            .map(|n| (n - promedio).abs())
            .sum::<f64>()
            / validas.len() as f64;

        self.promedio = promedio;
        self.desviacion_media = desviacion_media;
    }
}

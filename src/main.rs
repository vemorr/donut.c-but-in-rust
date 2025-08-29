use std::thread;
use std::time::Duration;

fn main() {
    let mut z = [0.0f32; 1760];
    let mut a = 0.0f32;
    let mut e = 1.0f32;
    let mut c = 1.0f32;
    let mut d = 0.0f32;
    let mut b = [' '; 1760];
    
    macro_rules! rotate {
        ($t:expr, $x:expr, $y:expr) => {
            let f = $x;
            $x -= $t * $y;
            $y += $t * f;
            let norm = (3.0 - $x * $x - $y * $y) / 2.0;
            $x *= norm;
            $y *= norm;
        };
    }
    
    loop {
        b.fill(' ');
        z.fill(0.0);
        
        let mut g = 0.0f32;
        let mut h = 1.0f32;
        
        for _j in 0..90 {
            let mut G = 0.0f32;
            let mut H = 1.0f32;
            
            for _i in 0..314 {
                let A = h + 2.0;
                let D = 1.0 / (G * A * a + g * e + 5.0);
                let t = G * A * e - g * a;
                
                let x = (40.0 + 30.0 * D * (H * A * d - t * c)) as i32;
                let y = (12.0 + 15.0 * D * (H * A * c + t * d)) as i32;
                
                let o = x + 80 * y;
                let N = (8.0 * ((g * a - G * h * e) * d - G * h * a - g * e - H * h * c)) as i32;
                
                if y > 0 && y < 22 && x > 0 && x < 80 && o >= 0 && o < 1760 && D > z[o as usize] {
                    z[o as usize] = D;
                    let chars = ".,-~:;=!*#$@".chars().collect::<Vec<char>>();
                    let index = if N > 0 { 
                        std::cmp::min(N as usize, chars.len() - 1) 
                    } else { 
                        0 
                    };
                    b[o as usize] = chars[index];
                }
                
                rotate!(0.02, H, G);
            }
            rotate!(0.07, h, g);
        }
        
        for k in 0..1761 {
            if k % 80 == 0 && k > 0 {
                println!();
            } else if k < 1760 {
                print!("{}", b[k]);
            }
        }
        
        rotate!(0.04, e, a);
        rotate!(0.02, d, c);
        
        thread::sleep(Duration::from_millis(15));
        print!("\x1b[23A");
    }
}

use std::f32;

trait Hitbox {
    fn center(&self) -> Vec2;
    fn radius(&self) -> f32;
}

#[derive(Copy, Clone)]
struct Vec2 {
    x: f32,
    y: f32,
}

struct Triangle {
    a: Vec2,
    b: Vec2,
    c: Vec2,
}

struct Rectangle {
    position: Vec2,
    size: Vec2,
}

impl Hitbox for Triangle {
    fn center(&self) -> Vec2 {
        Vec2 {
            x: (self.a.x + self.b.x + self.c.x) / 3.0,
            y: (self.a.y + self.b.y + self.c.y) / 3.0,
        }
    }

    fn radius(&self) -> f32 {
        let g = self.center();
        let da = (self.a.x - g.x) * (self.a.x - g.x) + (self.a.y - g.y) * (self.a.y - g.y);
        let db = (self.b.x - g.x) * (self.b.x - g.x) + (self.b.y - g.y) * (self.b.y - g.y);
        let dc = (self.c.x - g.x) * (self.c.x - g.x) + (self.c.y - g.y) * (self.c.y - g.y);
        da.max(db).max(dc).sqrt()
    }
}

impl Hitbox for Rectangle {
    fn center(&self) -> Vec2 {
        Vec2 {
            x: self.position.x + self.size.x / 2.0,
            y: self.position.y + self.size.y / 2.0,
        }
    }

    fn radius(&self) -> f32 {
        if self.size.x >= self.size.y {
            self.size.x / 2.0
        } else {
            self.size.y / 2.0
        }
    }
}

fn collide(first: &dyn Hitbox, second: &dyn Hitbox) -> bool {
    let center0 = first.center();
    let center1 = second.center();
    let vector = Vec2 {
        x: center1.x - center0.x,
        y: center1.y - center0.y,
    };
    let delta = f32::sqrt(vector.x * vector.x + vector.y * vector.y);
    delta <= first.radius() + second.radius()
}

fn main() {
    {
        let triangle = Triangle {
            a: Vec2 { x: 0.0, y: 0.0 },
            b: Vec2 { x: 5.0, y: 0.0 },
            c: Vec2 { x: 2.5, y: 5.0 },
        };
        let rectangle = Rectangle {
            position: Vec2 { x: 2.0, y: 1.0 },
            size: Vec2 { x: 2.0, y: 2.0 },
        };
        assert!(
            collide(&triangle, &rectangle) == true,
            "Expected collision to be true"
        );
        println!("Passed first collision test");
    }
    {
        let triangle = Triangle {
            a: Vec2 { x: 0.0, y: 0.0 },
            b: Vec2 { x: 5.0, y: 0.0 },
            c: Vec2 { x: 2.5, y: 5.0 },
        };
        let rectangle = Rectangle {
            position: Vec2 { x: 6.0, y: 1.0 },
            size: Vec2 { x: 2.0, y: 2.0 },
        };
        assert!(
            collide(&triangle, &rectangle) == false,
            "Expected collision to be false"
        );
        println!("Passed second collision test");
    }
}

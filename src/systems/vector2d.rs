use std::ops::Add;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;
use std::ops::Div;



//DODAC EQUALS
#[derive(Debug, Clone, Copy)]
#[derive(PartialEq)]
pub struct Vector2d {
    pub x: f32,
    pub y: f32,
}


impl Vector2d{
    pub(crate) fn new(x:f32, y:f32) ->Vector2d{
        Vector2d{
            x,y
        }
    }

    fn dot(&self,other:&Vector2d)->f32{
        self.x*other.x+self.y*other.y
    }

    pub fn length(&self)->f32{
        (self.x.powi(2)+self.y.powi(2)).sqrt()
    }
    pub fn normalize(&self)->Vector2d{
        let len = self.length();
        Vector2d::new(self.x/len,self.y/len)
    }

    pub(crate) fn lerp(&self, other:&Vector2d, t:f32) ->Vector2d{
        Vector2d::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

}
impl Add for Vector2d{
    type Output = Vector2d;
    fn add(self,other: Vector2d ) -> Self::Output {
        Vector2d::new(self.x+other.x,self.y+other.y)
    }
}

impl Mul<f32> for Vector2d{
    type Output=Vector2d;

    fn mul(self, rhs: f32) ->Self::Output{
        Vector2d::new(self.x*rhs,self.y*rhs)
    }
}

impl Neg for Vector2d{
    type Output=Vector2d;

    fn neg(self) -> Self::Output {
        Vector2d::new(self.x* -1f32, self.y*-1f32)
    }

}

impl Sub for Vector2d{

    type Output = Vector2d;

    fn sub(self, other:Vector2d) -> Self::Output {
        Vector2d::new(self.x-other.x,self.y-other.y)
    }
}

impl Div<f32> for Vector2d{
    type Output = Vector2d;

    fn div(self, rhs: f32) -> Self::Output {
        Vector2d::new(self.x/rhs , self.y/rhs )
    }
}

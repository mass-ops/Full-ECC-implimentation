
use rand::RngExt;
use num_bigint::{BigInt,BigRng010};
use std::{collections::hash_map::DefaultHasher, hash::{Hash, Hasher}};

type Big=BigInt;
const zero:Big=Big::ZERO;
const one:Big=Big::ONE;
#[derive(Debug)]
pub struct Curve{
    pub a:i128,
    pub b:i128,
    pub p:i128
}
#[derive(Debug,Clone)]
pub enum Point{
    Inf,
    Coordinate(i128,i128)
}
impl Curve{
    fn new(a:i128,b:i128,p:i128)->Result<Curve,&'static str>{

        if ((4*a.pow(3))+(27*b.pow(4))).rem_euclid(p) != 0{
            "these are valid parameters";
        }
        
        Ok(Curve{
            a:a,
            b:b,
            p:p
        })
        

    }
    fn check_point(&self,point:Point)->bool{
        let a=self.a;
        let b=self.b;
        let p=self.p;
        match point{
            Point::Coordinate(x,y)=>{
                if y.pow(2).rem_euclid(p) == (x.pow(3) + self.a*x + self.b).rem_euclid(p){
                    true
                }
                else{
                    false
                }
            }
            Point::Inf=>{
                true
            }
        
        }



    }
    fn mod_inv(&self,n:i128)->i128{
        let mut exp=self.p-2;
        let mut base=n.rem_euclid(self.p);
        let mut result=1;
        while exp>0{
            if exp%2==1{
                result=(result*base).rem_euclid(self.p);
            }
            base=base.pow(2).rem_euclid(self.p);
            exp/=2;

        }
        result
    }
    fn negate(&self,point:Point)->Point{
        match point{
            Point::Coordinate(x,y)=>{
                if y<0{
                    Point::Coordinate(x,y.rem_euclid(self.p))
                }
                else{
                    Point::Coordinate(x,y)
                }

            }
            Point::Inf =>{
                Point::Inf
            }
        }


    }
    fn point_add(&self,p1:&Point,p2:&Point)->Point{
        match (p1,p2){
            (Point::Inf,Point::Inf)=>{
                Point::Inf
            }
            (Point::Coordinate(x1,y1 ),
            Point::Coordinate(x2,y2 ))=>{
                if x1==x2 && (y1+y2).rem_euclid(self.p)==0{
                    Point::Inf
                }
                else if x1==x2 && y1==y2 {
                    let lan=((3*x1.pow(2)+self.a)*(self.mod_inv(2*y1))).rem_euclid(self.p);
                    let x3=((lan.pow(2))-x1-x2).rem_euclid(self.p);
                    let y3=(lan*(x1-x3)-y1).rem_euclid(self.p);
                    Point::Coordinate(x3, y3)
                }
                else{
                    let lan=((y2-y1)*(self.mod_inv(x2-x1))).rem_euclid(self.p);
                    let x3=((lan.pow(2))-x1-x2).rem_euclid(self.p);
                    let y3=(lan*(x1-x3)-y1).rem_euclid(self.p);
                    Point::Coordinate(x3, y3)
                }
            }
            (Point::Coordinate(x, y),Point::Inf)=>{
                Point::Coordinate(*x, *y)
            }
            (Point::Inf,Point::Coordinate(x,y ))=>{
                Point::Coordinate(*x, *y)
            }

        

        }
        
    }
    fn mult_scalar(&self,k:Big,point:Point)->Point{
        let mut current=point;
        let mut result=Point::Inf;
        let two:Big=Big::from(2);

        
        for i in 0..k.bits(){
            if  k.bit(i){
                result=self.point_add(&current, &result);
            }
            current=self.point_add(&current, &current);

        }


        result
    }

}
fn hasher(sym:i128,index:usize)->i128{
    let mut hasher=DefaultHasher::new();
    sym.hash(&mut hasher);
    index.hash(&mut hasher);

    hasher.finish() as i128
    
}


fn main() {
    let curve = Curve::new(2, 3, 97).expect("Failed to create curve");
    
    let two:Big=Big::from(2);




    let p1 = Point::Coordinate(3, 6);
    let p2 =Point::Coordinate(3, 6);


    let mut rnd =rand::rng();

    let mut kalice=rnd.random_bigint(255);
    let mut kalice1=kalice.clone();
    let alice_pub=curve.mult_scalar(kalice, p1);

    let mut kbob =rnd.random_bigint(255);
    let mut kbob1=kbob.clone();
    let bob_pub =curve.mult_scalar(kbob, p2);


    println!("this is alice pub key:{:?}",alice_pub);
    println!("this bob pub key:{:?}",bob_pub);




    let shared_key_alice=curve.mult_scalar(kalice1, bob_pub);
    let shared_key_bob=curve.mult_scalar(kbob1, alice_pub);



    println!("shared keys:{:?},{:?}",shared_key_alice,shared_key_bob);
    let mut x_sec:i128=0;
    if let Point::Coordinate(x,y )=shared_key_alice{
        x_sec=x;
    };

    let message=[55,66,32,543,756];
    for i in 0..message.len(){
        let hash=hasher(x_sec,i);
        println!("this the clear text before encryption : {}",message[i]);
        println!("the hash for this round is : {}",hash);
        let cipher=message[i]^hash;
        println!("the encrypted symbol : {}",cipher);

        let decrypted=cipher^hash;
        println!("the decrypted symbol : {}",decrypted);


        println!("***************")
    }
 


}

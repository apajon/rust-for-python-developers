maturin develop
python -c 'import atelier_native as a; print(a.__file__); assert a.norm(3,4)==5'
python -c 'from atelier_native import norm; assert norm(0,0)==0'

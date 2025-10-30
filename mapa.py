class Nodo:
    def __init__(self):
        self.c = None
        self.h = None
        self.f = None
        self.padre = None

class ListaEnlazada:
    def __init__(self):
        self.pila = None

    def insertar(self, c, h):
        nuevo_nodo = Nodo()
        nuevo_nodo.c = c
        nuevo_nodo.h = h
        nuevo_nodo.f = c+h

    
    

if __name__ == '__main__':

    Mapa = [
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,1,1,0,0],
        [0,0,0,2,0,0,1,3,0,0],
        [0,0,0,0,0,1,1,0,0,0],
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,0,0,0,0],
        [0,0,0,0,0,0,0,0,0,0]
        ]
    for i in Mapa:
            print([i])
    
    enlace = ListaEnlazada()
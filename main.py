class Node:
    def __init__(self, c, h):
        self.c = c
        self.h = h
        self.f = None
        self.padre = None

class ListaEnlazada:
    def __init(self):
        self.cabeza = None

    def CrearNodo(self, nuevo_dato):
        nuevo_nodo = Node(nuevo_dato)
        nuevo_nodo.next = self.cabeza



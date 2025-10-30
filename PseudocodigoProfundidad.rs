Crear Matriz mapa[]


Clase nodo:
    constructor(casilla):
        anterior

.

Clase pila:
    constructor():
        pibote
.


Clase funcionalidad:

    Escanear punto_inicial, punto_final // En forma de tuplas

    Lista casillas_recorridas
    Lista casillas_sin_recorrer

    prioridad = GenerarPrioridad()

    punto_actual = punto_inicial
    auxiliar = None
    punto_anterior = None

    Para Cada i En Reversa(prioridad) Hacer:
        
        Si prioridad[i] == A:
            auxiliar = mapa[punto_actual[0]-1][punto_actual[1]] 
            punto_anterior = A  

        O Si prioridad[i] == D:
            auxiliar = mapa[punto_actual[0]][punto_actual[1]+1]  
            punto_anterior = D

        O Si prioridad[i] == B:
            auxiliar = mapa[punto_actual[0]+1][punto_actual[1]]
            punto_anterior = B

        O Si prioridad[i] == I:
            auxiliar = mapa[punto_actual[0]][punto_actual[1]-1]
            punto_anterior = I  

        Si auxiliar No Es muro:
            auxiliar.ConvertirTupla() // mapa[i][j] -> (i, j)
            IngresarEnPila(auxiliar)   


    Mientras punto_actual != punto_final Y Ademas pila != None:

        siguiente_casilla = RetirarPila()
        punto_anterior = punto_actual
        punto_actual = siguiente_casilla

        Si punto_actual == punto_final
            return "Ganador"

        Para Cada i En Reversa(prioridad) Hacer:
        
            Si prioridad[i] == A:
                auxiliar = mapa[punto_actual[0]-1][punto_actual[1]]   
            O Si prioridad[i] == D:
                auxiliar = mapa[punto_actual[0]][punto_actual[1]+1]  
            O Si prioridad[i] == B:
                auxiliar = mapa[punto_actual[0]+1][punto_actual[1]]
            O Si prioridad[i] == I:
                auxiliar = mapa[punto_actual[0]][punto_actual[1]-1]

            Si auxiliar No Es muro:
                auxiliar.ConvertirTupla() // mapa[i][j] -> (i, j)
                IngresarEnPila(auxiliar)


    

    Funcion GenerarPrioridad():
        return matriz_prioridad // ej [A,D,B,I]

    Funcion Avanzar():

    Funcion RetirarPila():
        return casilla_pendiente

    Funcion IngresarEnPila():

    Funcion ObservarCasillasLibres(punto_actual, direccion):
.
 

    Funcion GenerarPrioridad(mapa)
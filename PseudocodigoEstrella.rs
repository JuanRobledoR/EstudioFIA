//Nodo inicial
//Nodo final
//Nodo actual
//Lista abierta (vecinos sin recorrer)
//Lista cerrada (nodos ya recorridos)

Crear Lista lista_abierta = None
Crear Lista lista_cerrada = None

Definir nodo_inicial, nodo_final

//ESTRUCTURA DE LOS NODOS
//    Nodo(costo, herautica){
//      c = costo [distancia entre el nodo padre y el actual]
//      h = herautica [distancia entre el nodo actual y el nodo final]
//      f = c + h [función sumatoria]
//  }

lista_abierta.agregar(nodo_inicial)
nodo_inicial.f = 0

Mientras lista_abierta != None:

    Crear Nodo = nodo_actual
    nodo_actual = menor_f(lista_abierta)
    lista_abierta[nodo_actual.item()].delete()
    lista_cerrada.agregar(nodo_actual)

    //Caso final
    Si nodo_actual == nodo_final
        ruta = crear_ruta(nodo_actual)
        Return ruta
    
    Crear Lista vecinos_nodo_actual
    //Definir los vecinos

    Para Cada vecino En La Lista vecinos_nodo_actual:
        Si vecino Esta En lista_cerrada || Si vecino Es Un muro:
            Terminar Iteracion
        
        vecino.g = nodo_actual.g + distancia(vecino, nodo_actual)
        vecino.h = distancia(vecino, nodo_final)
        vecino.f = vecino.g + vecino.h

        Si vecino.posicion Esta En lista_abierta:
            Si vecino.g > lista_abierta[i]
                Terminar Iteracion
        
        lista_abierta.agregar(vecino)
# Scripts e Reatividade em OrbisML

## Visão Geral

OrbisML suporta blocos de script para adicionar lógica e reatividade às suas páginas e componentes.

## Bloco $script

### Sintaxe Básica

```orbis
$script
    const nome = "João"
    const idade = 25
```

### Uso em Página

```orbis
@page index
    :div
        :h1 -> "Olá, {nome}!"
        :p -> "Idade: {idade}"
    
    $script
        const nome = "João"
        const idade = 25
```

## Bloco $server

Código que executa no servidor (para SSR):

```orbis
$server
    export function getData() {
        return { message: "Hello from server" }
    }
```

## Estado Reativo

### Declarando Estado

```orbis
$script
    $state contador = 0
    $state usuario = { nome: "João", email: "joao@exemplo.com" }
```

### Atualizando Estado

```orbis
$script
    $state contador = 0
    
    function incrementar() {
        contador = contador + 1
    }
    
    function decrementar() {
        contador = contador - 1
    }

:div
    :p -> "Contador: {contador}"
    :button @click="incrementar" -> "+"
    :button @click="decrementar" -> "-"
```

## Efeitos Colaterais

### $effect

Executa quando o estado muda:

```orbis
$script
    $state nome = ""
    
    $effect {
        console.log("Nome mudou para:", nome)
    }

:input @input="(e) => nome = e.target.value"
:p -> "Você digitou: {nome}"
```

## Computed Values

### $derived

Valores derivados do estado:

```orbis
$script
    $state preco = 100
    $state quantidade = 5
    
    $derived total = preco * quantidade

:p -> "Total: {total}"
```

## Funções

### Definindo Funções

```orbis
$script
    function saudacao(nome) {
        return "Olá, " + nome + "!"
    }
    
    function calcular(a, b) {
        return a + b
    }
```

### Usando em Eventos

```orbis
$script
    function handleClick() {
        alert("Clicou!")
    }
    
    function handleInput(e) {
        console.log(e.target.value)
    }

:button @click="handleClick" -> "Clique"
:input @input="handleInput"
```

## Manipulação de Arrays

```orbis
$script
    $state itens = ["Item 1", "Item 2", "Item 3"]
    
    function adicionar() {
        itens.push("Novo Item")
    }
    
    function remover(index) {
        itens.splice(index, 1)
    }

~each itens as item, index
    :div
        :p -> item
        :button @click="() => remover(index)" -> "Remover"

:button @click="adicionar" -> "Adicionar"
```

## Objetos

```orbis
$script
    $state usuario = {
        nome: "João",
        email: "joao@exemplo.com",
        admin: true
    }
    
    function toggleAdmin() {
        usuario.admin = !usuario.admin
    }

:p -> "Nome: {usuario.nome}"
:p -> "Email: {usuario.email}"
?if usuario.admin
    :p -> "Usuário é admin"
:button @click="toggleAdmin" -> "Toggle Admin"
```

## Condicionais em Scripts

```orbis
$script
    $state idade = 18
    
    const podeDirigir = idade >= 18
    const categoria = idade < 12 ? "Crianca" : 
                     idade < 18 ? "Adolescente" : "Adulto"

:p -> "Pode dirigir: {podeDirigir}"
:p -> "Categoria: {categoria}"
```

## Import/Export

### Import

```orbis
$script
    import { formatDate } from "./utils.obm"
    import api from "./api.obm"
```

### Export

```orbis
$script
    export const API_URL = "https://api.exemplo.com"
    
    export function getData() {
        return api.get("/data")
    }
```

## Exemplo Completo

```orbis
@page contador
    :div class="container"
        :h1 -> "Contador Reativo"
        
        :div class="contador"
            :p -> "Valor: {contador}"
            :p -> "Dobro: {dobro}"
            
        :div class="botoes"
            :button @click="decrementar" -> "-"
            :button @click="resetar" -> "Reset"
            :button @click="incrementar" -> "+"
        
        :div class="historico"
            :h3 -> "Histórico"
            ~each historico as item
                :p -> "{item}"
    
    $script
        $state contador = 0
        $state historico = []
        
        $derived dobro = contador * 2
        
        function incrementar() {
            contador = contador + 1
            historico.push("+" + 1)
        }
        
        function decrementar() {
            contador = contador - 1
            historico.push("-" + 1)
        }
        
        function resetar() {
            contador = 0
            historico = []
        }
    
    #style
        .container
            text-align: center
            padding: 20px
            
        .contador
            font-size: 48px
            margin: 20px 0
            
        .botoes button
            padding: 10px 20px
            margin: 0 5px
            font-size: 18px
```

---

## Próximos Passos

- [CLI](./cli.md) - Comandos do terminal
- [API](./api.md) - Referência da API

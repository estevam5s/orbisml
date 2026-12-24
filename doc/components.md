# Componentes em OrbisML

## Visão Geral

Componentes são blocos reutilizáveis de UI que encapsulam estrutura, estilo e comportamento. Eles permitem criar interfaces modulares e manteníveis.

## Definindo Componentes

### Sintaxe Básica

```orbis
@component NomeDoComponente
    :div
        :h2 -> "Título do Componente"
        :slot
```

### Componente com Props

Props são parâmetros que o componente aceita:

```orbis
@component Botao
    -> label: String
    -> variant: String
    
    :button class="btn btn-{variant}" -> label
```

### Usando Props em Expressões

```orbis
@component Card
    -> titulo: String
    -> imagem: String
    
    :div class="card"
        :img src="{imagem}" alt="{titulo}"
        :h3 -> titulo
        :slot
```

## Usando Componentes

### Importando Componentes

```orbis
@use "./components/Button.obm"
@use "./components/Card.obm"
```

### Usando Componente Importado

```orbis
:div
    @Button label="Clique Aqui" variant="primary"
    @Card titulo="Meu Card" imagem="foto.jpg"
        :p -> "Conteúdo do card"
```

## Props

### Tipos Suportados

```orbis
-> nome: String
-> idade: Number
-> ativo: Boolean
-> itens: Array
-> config: Object
-> callback: Function
```

### Props Opcionais

```orbis
@component Badge
    -> texto: String
    -> tipo: String  // opcional, padrão: "default"
    
    :span class="badge badge-{tipo}" -> texto
```

### Props com Valores Padrão

O componente pode definir valores padrão:

```orbis
@component Input
    -> tipo: String
    -> placeholder: String
    
    :input type="{tipo}" placeholder="{placeholder}"
```

## Slots

### Slot Padrão

```orbis
@component Modal
    :div class="modal"
        :div class="modal-content"
            :slot
```

Uso:

```orbis
@Modal
    :h2 -> "Confirmar Ação"
    :p -> "Tem certeza?"
    :button -> "Confirmar"
```

### Slot Nomeado

```orbis
@component Layout
    :div class="layout"
        :header
            ::header
        :main
            ::content
        :footer
            ::footer
```

Uso:

```orbis
@Layout
    ::header
        :logo -> "Meu Site"
    ::content
        :p -> "Conteúdo principal"
    ::footer
        :p -> "© 2024"
```

## Herança

### Estendendo Componentes

```orbis
@component BotaoPrimario
    extends Botao
    
    :button class="btn-primary" -> slot
```

## Exemplos

### Card Reutilizável

```orbis
@component Card
    -> titulo: String
    -> descricao: String
    -> imagem: String
    
    :div class="card"
        ?if imagem
            :img src="{imagem}" class="card-img"
        :div class="card-body"
            :h3 -> titulo
            :p -> descricao
            :slot
```

Uso:

```orbis
@Card titulo="Produto 1" descricao="Descrição do produto" imagem="produto1.jpg"
    :button -> "Comprar"
```

### Lista de Itens

```orbis
@component Lista
    -> itens: Array
    -> titulo: String
    
    :div class="lista"
        :h3 -> titulo
        ~each itens as item
            :div class="item"
                :slot
```

---

## Próximos Passos

- [Diretivas](./directives.md) - Aprenda controle de fluxo
- [Estilos](./styles.md) - Estilize seus componentes
- [Scripts](./scripts.md) - Adicione reatividade

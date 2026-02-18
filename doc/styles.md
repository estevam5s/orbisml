# Estilos em OrbisML

## Visão Geral

OrbisML inclui um sistema de estilos integrado que permite escrever CSS de forma intuitiva usando indentação e aninhamento.

## Bloco de Estilos

### Sintaxe `#style`

```orbis
#style
    .minha-classe
        color: red
        font-size: 16px
```

### Escopo Global

Defina estilos globais no nível da página:

```orbis
@page index
    #style
        :root
            cor-primaria: #007bff
            cor-secundaria: #6c757d
        body
            font-family: Arial, sans-serif
            margin: 0
            padding: 0
```

## Variáveis CSS

### :root

Defina variáveis globais:

```orbis
#style
    :root
        cor-primaria: #007bff
        cor-fundo: #ffffff
        espacamento: 16px
```

Uso:

```orbis
#style
    .botao
        background: var(cor-primaria)
        padding: var(espacamento)
```

## Aninhamento

### Estrutura Aninhada

```orbis
#style
    .card
        border: 1px solid #ccc
        padding: 16px
        
        .titulo
            font-size: 24px
            font-weight: bold
            
        .botao
            background: blue
```

Compila para:

```css
.card { border: 1px solid #ccc; padding: 16px; }
.card .titulo { font-size: 24px; font-weight: bold; }
.card .botao { background: blue; }
```

### Referência ao Pai (&)

Use `&` para referenciar o elemento pai:

```orbis
#style
    .botao
        background: blue
        color: white
        
        &:hover
            background: darkblue
            
        &:active
            background: navy
```

## Pseudo-classes

```orbis
#style
    input
        border: 1px solid #ccc
        
        &:focus
            border-color: blue
            outline: none
            
        &:hover
            background: #f5f5f5
```

## Pseudo-elementos

```orbis
#style
    .titulo
        &::before
            content: "→ "
            
        &::after
            content: " ←"
```

## Media Queries

```orbis
#style
    .container
        width: 100%
        
        @media (min-width: 768px)
            width: 750px
            
        @media (min-width: 1024px)
            width: 1000px
```

## Estilos em Componentes

### Scoped Styles

Estilos definidos em componentes são automaticamente escopados:

```orbis
@component Card
    -> titulo: String
    
    :div class="card"
        :h3 -> titulo
        :slot
    
    #style
        .card
            border: 1px solid #ddd
            border-radius: 8px
            padding: 16px
```

## Propriedades Suportadas

### Box Model

- `width`, `height`
- `margin`, `padding`
- `border`, `border-radius`

### Tipografia

- `font-family`, `font-size`, `font-weight`
- `color`, `text-align`
- `line-height`

### Flexbox

- `display: flex`
- `flex-direction`
- `justify-content`, `align-items`
- `gap`

### Grid

- `display: grid`
- `grid-template-columns`
- `grid-gap`

### Cores

- `background`, `background-color`
- `color`
- `border-color`

### Efeitos

- `box-shadow`
- `opacity`
- `transition`
- `transform`

## Exemplo Completo

```orbis
@page index
    #style
        :root
            cor-primaria: #007bff
            cor-fundo: #f8f9fa
            borda-arredondada: 8px
        
        body
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif
            background: var(cor-fundo)
            margin: 0
            padding: 20px
        
        .container
            max-width: 1200px
            margin: 0 auto
        
        .card
            background: white
            border-radius: var(borda-arredondada)
            box-shadow: 0 2px 4px rgba(0,0,0,0.1)
            padding: 20px
            margin-bottom: 20px
            
            .titulo
                font-size: 24px
                margin-bottom: 12px
                color: #333
            
            .botao
                background: var(cor-primaria)
                color: white
                border: none
                padding: 10px 20px
                border-radius: 4px
                cursor: pointer
                
                &:hover
                    background: #0056b3
                
                &:active
                    transform: scale(0.98)
        
        @media (max-width: 768px)
            .container
                padding: 10px
                
            .card
                padding: 15px
```

---

## Próximos Passos

- [Scripts](./scripts.md) - Adicione reatividade
- [CLI](./cli.md) - Comandos do terminal

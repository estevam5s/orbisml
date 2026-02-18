# Diretivas em OrbisML

## Visão Geral

Diretivas são instruções especiais que controlam o fluxo de execução e renderização dos templates.

## Condicionais

### ?if

Renderiza conteúdo condicionalmente:

```orbis
?if usuario_logado
    :p -> "Bem-vindo, {nome}!"
```

### ?unless

Renderiza quando a condição é falsa:

```orbis
?unless esta_autenticado
    :a href="/login" -> "Entrar"
```

### ?else

Ramificação else:

```orbis
?if tem_admin
    :p -> "Você é admin"
?else
    :p -> "Acesso restrito"
```

## Loops

### ~each

Itera sobre arrays:

```orbis
~each produtos as produto
    :div class="produto"
        :h3 -> produto.nome
        :p -> produto.preco
```

### ~each com Índice

```orbis
~each itens as item, indice
    :p -> "{indice}: {item.nome}"
```

### ~range

Itera em um intervalo numérico:

```orbis
~range 1 as 5
    :span -> "{i}"
```

### ~while

Loop enquanto condição é verdadeira:

```orbis
~while contador < 10
    :span -> "{contador}"
```

## Importação

### @use

Importa módulos e arquivos:

```orbis
@use "./utils.obm"
@use "./components/Button.obm" as Btn
```

### @import (Alias)

```orbis
@import "./components/Header.obm"
```

## Estrutura de Página

### @page

Define uma página:

```orbis
@page index
    :html
        :head
            :title -> "Minha Página"
        :body
            :h1 -> "Olá Mundo"
```

### @component

Define um componente reutilizável:

```orbis
@component Botao
    -> label: String
    
    :button -> label
```

### @layout

Define um layout mestres:

```orbis
@layout MainLayout
    :html
        :head
            :slot
        :body
            :header
            :main
                ::content
            :footer
```

Uso com slots:

```orbis
@MainLayout
    ::content
        :p -> "Conteúdo da página"
```

## Slots

### Slot Padrão

```orbis
:: 
   Conteúdo padrão
```

### Slot Nomeado

```orbis
:: header
    :logo -> "Meu Site"
```

---

## Tabela de Diretivas

| Diretiva | Descrição |
|----------|-----------|
| `@page` | Define uma página |
| `@component` | Define um componente |
| `@layout` | Define um layout |
| `@use` | Importa módulo |
| `@import` | Alias para use |
| `?if` | Condicional positiva |
| `?unless` | Condicional negativa |
| `?else` | Ramificação else |
| `~each` | Loop em array |
| `~range` | Loop numérico |
| `~while` | Loop condicional |
| `::` | Slot padrão |
| `::nome` | Slot nomeado |

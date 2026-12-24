# Sintaxe OrbisML

## Visão Geral

OrbisML usa uma sintaxe baseada em indentação (como Python) para definir a estrutura HTML. Não há necessidade de tags de fechamento - a indentação define a hierarquia.

## Elementos

### Sintaxe Básica

```
:nome_tag
    conteúdo_filho
```

### Exemplos

```orbis
:html
    :head
        :title -> "Minha Página"
    :body
        :div
            :h1 -> "Título Principal"
            :p -> "Parágrafo de exemplo"
```

### Elementos Vazios (Void)

Elementos como `<img>`, `<br>`, `<meta>` são automaticamente auto-fechados:

```orbis
:div
    :img src="logo.png" alt="Logo"
    :br
    :hr
```

## Atributos

### Atributos Simples

```orbis
:class="minha-classe"
:id="meu-id"
:href="https://exemplo.com"
:target="_blank"
```

### Atributos Booleanos

```orbis
:input type="checkbox" checked
:button type="submit" disabled
```

### Atributos com Expressões

```orbis
:div class="item {classe_extra}"
:href="/user/{user_id}"
```

## Conteúdo de Texto

### Sintaxe `->`

Use `->` para definir conteúdo de texto:

```orbis
:p -> "Texto direto"
:span -> variavel
:h1 -> "Olá {nome}"
```

## Comentários

```orbis
// Comentário de linha única

/*
 * Comentário
 * multi-linha
 */
```

## Palavras Reservadas

### Diretivas

- `@page` - Define uma página
- `@component` - Define um componente
- `@use` - Importa um módulo
- `@import` - Importa um componente
- `@layout` - Define o layout

### Blocos

- `#style` - Bloco de estilos CSS
- `$script` - Bloco de scripts JavaScript
- `$server` - Bloco de código server-side

### Controle de Fluxo

- `?if` - Condicional
- `?unless` - Condicional negativa
- `~each` - Loop
- `~range` - Loop de intervalo
- `~while` - Loop enquanto

### Slots

- `::` - Slot padrão
- `::nome` - Slot nomeado

### Propriedades

- `->` - Conteúdo de texto ou propriedade

## Caracteres Especiais

### Escape

Use `\` para escapar caracteres especiais:

```orbis
:p -> "Valor: \{ preco \}"
```

### Strings

Aspas duplas ou simples:

```orbis
:string="valor"
:string='valor'
```

## Nomeação

### Componentes

Use PascalCase:

```orbis
@component MeuComponente
```

### Elementos HTML

Use minúsculas:

```orbis
:div
:meu-elemento-personalizado
```

### Variáveis

Use camelCase ou snake_case:

```orbis
:nomeDaVariavel
:minha_variavel
```

## Exemplo Completo

```orbis
@page index
    :html lang="pt-BR"
        :head
            :meta charset="utf-8"
            :meta name="viewport" content="width=device-width, initial-scale=1"
            :title -> "Minha Aplicação"
            #style
                :root
                    cor-primaria: #007bff
                body
                    font-family: Arial
                    margin: 0
        :body
            :header
                :nav
                    :a href="/" -> "Home"
                    :a href="/sobre" -> "Sobre"
            :main
                :h1 -> "Bem-vindo"
                ?if usuario_logado
                    :p -> "Olá, {nome_usuario}!"
                ?unless usuario_logado
                    :a href="/login" -> "Entrar"
            :footer
                :p -> "© 2024 Minha Empresa"
            $script
                const usuario_logado = true
                const nome_usuario = "João"

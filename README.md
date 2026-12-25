<div align="center">

<img src="docs/marca/logo.svg" alt="Logo: OrbisML" width="120" />

# OrbisML: interfaces web escritas por recuo, sem fechar tag

**Você escreve pelo recuo da linha, e o compilador em Rust entrega o HTML.**

Linguagem de marcação para criar páginas com menos ruído que o HTML. O compilador, escrito em Rust, passa pelo lexer, pelo parser e pelo gerador, e produz HTML pronto para o navegador.

🔗 **Primeiros passos:** [doc/getting-started.md](doc/getting-started.md) · **Sintaxe:** [doc/syntax.md](doc/syntax.md) · **Linha de comando:** [doc/cli.md](doc/cli.md)

> 🤝 **Vai continuar o projeto (você ou outro agente/dev)?** O compilador está em `src/compiler/` (lexer, parser, ast, generator) e os comandos em `src/cli/mod.rs`. A pasta `target/`, com o resultado da compilação, foi enviada por engano ao Git e responde por quase todos os arquivos: não edite nada nela.

<br/>

![Rust](https://img.shields.io/badge/Rust-CE422B?style=for-the-badge&logo=rust&logoColor=white)
![Cargo](https://img.shields.io/badge/Cargo-000000?style=for-the-badge&logo=rust&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![CLI](https://img.shields.io/badge/CLI-16181D?style=for-the-badge&logoColor=white)

</div>

---

## 📑 Sumário

1. [O que é](#-o-que-é)
2. [É um SaaS ou Micro-SaaS?](#-é-um-saas-ou-micro-saas)
3. [Visão geral em números](#-visão-geral-em-números)
4. [O que é OrbisML?](#-o-que-é-orbisml)
5. [Instalação](#-instalação)
6. [Primeiro Projeto](#-primeiro-projeto)
7. [Sintaxe Básica](#-sintaxe-básica)
8. [Elementos](#-elementos)
9. [Atributos](#-atributos)
10. [Diretivas](#-diretivas)
11. [Componentes](#-componentes)
12. [Controle de Fluxo](#-controle-de-fluxo)
13. [Estilos](#-estilos)
14. [Scripts](#-scripts)
15. [Slots](#-slots)
16. [Eventos](#-eventos)
17. [Expressões](#-expressões)
18. [CLI](#-cli)
19. [Configuração](#-configuração)
20. [Exemplos Avançados](#-exemplos-avançados)
21. [Guia de Referência Rápida](#-guia-de-referência-rápida)
22. [Contribuindo](#-contribuindo)
23. [Agradecimentos](#-agradecimentos)
24. [Estrutura de pastas](#-estrutura-de-pastas)
25. [Perguntas frequentes](#-perguntas-frequentes)
26. [Licença](#-licença)

---

## 🎯 O que é

OrbisML: linguagem de marcação moderna para criar interfaces web com sintaxe limpa baseada em indentação, unindo a simplicidade do HTML ao poder de JSX e Pug. Compilador escrito em Rust que gera HTML, com exemplos e documentação.

---

## 🏷 É um SaaS ou Micro-SaaS?

Linguagem de programação aberta a estudo. Não é um serviço.

---

## 📊 Visão geral em números

| Item | Quantidade |
|---|---|
| Linhas de Rust escritas à mão | cerca de 3.300 |
| Etapas do compilador | 4 (lexer, parser, árvore e gerador) |
| Guias em `doc/` | 8 |
| Projeto de exemplo | 1 (locadora) |

Contagem de 25/12/2026, sem a pasta `target/`.

---

## 📌 O que é OrbisML?

OrbisML é uma linguagem de marcação moderna e expressiva projetada para criar interfaces web de forma rápida e elegante. Ela combina a simplicidade de HTML com a poder de linguagens como JSX e Pug, oferecendo uma sintaxe limpa baseada em indentação que é fácil de ler e manter.

### Características Principais

- **Sintaxe Limpa**: Baseada em indentação, sem tags de fechamento
- **Componentização**: Suporte a componentes reutilizáveis
- **Estilos Integrados**: CSS dentro dos componentes
- **Reatividade**: Estado reativo integrado
- **Compilação Eficiente**: Gera HTML otimizado
- **Extensibilidade**: Directivas personalizadas

---

## 💻 Instalação

### Pré-requisitos

- Rust 1.70 ou superior
- Cargo (geralmente incluído com Rust)

### Compilando deste repositório

```bash
git clone https://github.com/estevam5s/orbisml.git
cd orbisml
cargo install --path .
```

### Verificando a Instalação

```bash
orbis --version
```

---

## 📌 Primeiro Projeto

### Criando um Novo Projeto

```bash
orbis create meu-projeto
cd meu-projeto
npm install
orbis dev
```

### Estrutura de Diretórios

```
meu-projeto/
├── src/
│   ├── pages/        # Páginas da aplicação
│   ├── components/   # Componentes reutilizáveis
│   ├── layouts/      # Layouts mestres
│   ├── styles/       # Estilos globais
│   └── scripts/      # Scripts e stores
├── public/           # Arquivos estáticos
├── dist/            # Saída compilada
├── orbis.config.js   # Configuração
└── package.json
```

### Compilando para Produção

```bash
orbis build
```

Os arquivos compilados serão gerados no diretório `dist/`.

---

## 📌 Sintaxe Básica

### Estrutura de Elementos

Elementos em OrbisML começam com `:` seguido pelo nome da tag:

```orbis
:div
    :p -> "Olá, Mundo!"
```

Compila para:

```html
<div>
  <p>Olá, Mundo!</p>
</div>
```

### Texto em Elementos

Use `->` para inserir texto:

```orbis
:h1 -> "Título Principal"
:p -> "Este é um parágrafo"
```

### Comentários

```orbis
@comment
    Este é um comentário
    que pode ter múltiplas linhas
```

---

## 📌 Elementos

### Elementos HTML Comuns

```orbis
:html
    :head
        :title -> "Minha Página"
        :meta charset="utf-8"
        :meta name="viewport" content="width=device-width, initial-scale=1.0"
        :link rel="stylesheet" href="style.css"
    :body
        :header
            :nav
                :a href="/" -> "Início"
                :a href="/sobre" -> "Sobre"
        :main
            :article
                :h2 -> "Título do Artigo"
                :p -> "Conteúdo do artigo..."
            :aside
                :h3 -> "Barra Lateral"
        :footer
            :p -> "© 2024 Minha Empresa"
```

### Elementos Sem Conteúdo (Void Elements)

```orbis
:meta charset="utf-8"
:br
:hr
:img src="imagem.jpg" alt="Descrição"
:input type="text" placeholder="Digite aqui"
:link rel="preconnect" href="https://fonts.googleapis.com"
```

---

## 📌 Atributos

### Atributos Simples

```orbis
:div id="main"
    :p class="destaque"
        :a href="https://exemplo.com" -> "Clique aqui"
```

### Atributos com Valores

```orbis
:input type="text" placeholder="Seu nome" required
:input type="email" name="email" value="usuario@exemplo.com"
:img src="foto.jpg" alt="Minha foto" width="300" height="200"
```

### Múltiplos Atributos

```orbis
:button 
    type="submit" 
    class="btn btn-primary" 
    disabled
    -> "Enviar"
```

### Atributos Booleanos

Atributos sem valor são treated as booleanos (true):

```orbis
:input type="checkbox" checked
:input type="text" disabled
:button type="submit" disabled -> "Processando..."
```

### Classes e ID Rápidos

```orbis
.div#container
    .header.topo
    .content#main-content
```

---

## 🧠 Diretivas

Diretivas são instruções especiais que definem a estrutura da aplicação.

### @page - Definindo Páginas

```orbis
@page index
:html
    :body
        :h1 -> "Página Inicial"
```

### @component - Criando Componentes

```orbis
@component Button
    -> label: string
    -> variant: "primary" | "secondary" = "primary"
    
    :button class="btn btn--{variant}" -> label
```

### @layout - Definindo Layouts

```orbis
@layout default
    ::header
        :header
            :nav -> "Minha Navegação"
    ::content
        :slot
    ::footer
        :footer -> "© 2024"
```

### @use / @import - Importando Recursos

```orbis
@use ./components/Button.obm
@use ./styles/global.obm
@import "./components/Header.obm"
```

---

## 📌 Componentes

### Definindo Componentes

```orbis
@component Card
    -> title: string
    -> description: string
    -> imageUrl: string = ""
    
    :article class="card"
        :if imageUrl
            :img src=imageUrl alt=title class="card-image"
        :div class="card-content"
            :h3 -> title
            :p -> description
```

### Usando Componentes

```orbis
:Card 
    title="Meu Card" 
    description="Descrição do card"
    imageUrl="/images/photo.jpg"
```

### Propriedades com Tipos

```orbis
@component UserProfile
    -> name: string
    -> age: number
    -> isActive: boolean = true
    -> tags: Array<string> = []
    
    :div class="user-profile"
        :h2 -> name
        :p -> "Idade: {age}"
        :if isActive
            :span class="badge" -> "Ativo"
```

---

## ⚡ Controle de Fluxo

### Condicionais

#### If

```orbis
?if user.isLogged
    :div -> "Bem-vindo, {user.name}!"
```

#### Unless (inverso de if)

```orbis
?unless user.isLogged
    :a href="/login" -> "Fazer Login"
```

#### Else

```orbis
?if isAdmin
    :button -> "Dashboard Admin"
?else
    :button -> "Área do Usuário"
```

### Loops

#### ~each - Iterando sobre arrays

```orbis
~each items as item
    :div class="item"
        :h3 -> item.title
        :p -> item.description
```

#### ~each com índice

```orbis
~each items as item, index
    :div class="item-{index}"
        :h3 -> "{index + 1}. {item.title}"
```

#### ~range - Range de números

```orbis
~range 1 as i
    :span -> "Item {i}"
```

#### ~while - Loop condicional

```orbis
~while count > 0
    :span -> "{count}"
    count = count - 1
```

---

## 📌 Estilos

### Estilos em Componentes

```orbis
@component Button
    -> label: string = "Clique"
    
    :button -> label
    
    #style
        button
            padding: 0.75rem 1.5rem
            border: none
            border-radius: 4px
            cursor: pointer
            background: #3498db
            color: white
            font-size: 1rem
        
        button:hover
            background: #2980b9
```

### Estilos Globais

```orbis
#global
    :root
        --primary: #3498db
        --secondary: #2ecc71
        --font-family: system-ui, sans-serif
    
    body
        margin: 0
        font-family: var(--font-family)
    
    .container
        max-width: 1200px
        margin: 0 auto
        padding: 0 1rem
```

### Classes e Seletores

```orbis
#style
    .container
        background: white
    
    #header
        background: var(--primary)
    
    button.primary
        background: blue
    
    button.disabled
        opacity: 0.5
        cursor: not-allowed
```

---

## ⌨ Scripts

### Bloco de Script

```orbis
$script
    const message = "Olá, Mundo!";
    console.log(message);
    
    function greet(name) {
        return `Olá, ${name}!`;
    }
```

### Estado Reativo

```orbis
$script
    let counter = $state(0);
    
    function increment() {
        counter = counter + 1;
    }
    
    export { counter, increment };
```

### Script no Servidor (SSR)

```orbis
$server
    import { db } from './database';
    
    export async function getUsers() {
        return await db.users.findAll();
    }
```

---

## 📌 Slots

### Definindo Slots em Componentes

```orbis
@component Modal
    -> title: string
    
    :div class="modal"
        :header class="modal-header"
            :h2 -> title
            :button class="close" -> "×"
        :div class="modal-body"
            :slot
        :footer class="modal-footer"
            :slot name="footer"
```

### Usando Slots

```orbis
:Modal title="Confirmar Ação"
    :p -> "Tem certeza que deseja continuar?"
    
    :@footer
        :button -> "Cancelar"
        :button class="primary" -> "Confirmar"
```

### Slots Nomeados

```orbis
:slot name="sidebar"
```

---

## 📌 Eventos

### Eventos inline

```orbis
:button @click="handleClick" -> "Clique em Mim"
:input @input="handleInput" @change="handleChange"
:form @submit="handleSubmit"
```

### handlers de Eventos

```orbis
:div @mouseover="handleHover" @mouseleave="handleLeave"
    :span -> "Passe o mouse aqui"
```

---

## 📌 Expressões

### Interpolação de Strings

```orbis
:p -> "Olá, {name}!"
:h3 -> "Total: {price * quantity}"
```

### Expressões Matemáticas

```orbis
:p -> "Resultado: {a + b}"
:p -> "Media: {(a + b) / 2}"
```

### Ternary

```orbis
:span -> isActive ? "Ativo" : "Inativo"
```

---

## ⌨ CLI

### Comandos Disponíveis

#### Criar Projeto

```bash
orbis create <nome> [--template <template>] [--typescript]
```

#### Desenvolvimento

```bash
orbis dev [--port 3000] [--host 127.0.0.1] [--open]
```

#### Build

```bash
orbis build [--minify] [--source-map] [--ssr] [--ssg]
```

#### Preview

```bash
orbis preview [--port 4173]
```

#### Gerar Recursos

```bash
orbis generate component <nome> [--path <caminho>]
orbis generate page <nome> [--path <caminho>]
orbis generate layout <nome> [--path <caminho>]
orbis generate store <nome> [--path <caminho>]
```

#### Outros Comandos

```bash
orbis lint      # Executa o linter
orbis update    # Atualiza o CLI
orbis info      # Informações do projeto
```

---

## 🔑 Configuração

### orbis.config.js

```javascript
export default {
  entry: './src/pages',
  output: './dist',
  components: './src/components',
  build: {
    target: 'es2020',
    minify: true,
    sourcemap: false,
  },
  devServer: {
    port: 3000,
    hot: true,
    open: true,
  },
};
```

---

## 📝 Exemplos Avançados

### Exemplo Completo de Página

```orbis
@page dashboard
:html
    :head
        :title -> "Dashboard"
        :meta charset="utf-8"
        :meta name="viewport" content="width=device-width, initial-scale=1.0"
    :body
        :header class="navbar"
            :div class="logo" -> "Meu App"
            :nav
                :a href="/" -> "Início"
                :a href="/perfil" -> "Perfil"
                :a href="/sair" -> "Sair"
        
        :main
            :section class="stats"
                :div class="stat-card"
                    :h3 -> "Usuários"
                    :p -> totalUsers
                :div class="stat-card"
                    :h3 -> "Vendas"
                    :p -> totalSales
                :div class="stat-card"
                    :h3 -> "Receita"
                    :p -> "R$ {revenue}"
            
            :section class="users"
                :h2 -> "Lista de Usuários"
                :table
                    :thead
                        :tr
                            :th -> "Nome"
                            :th -> "Email"
                            :th -> "Status"
                    :tbody
                        ~each users as user
                            :tr
                                :td -> user.name
                                :td -> user.email
                                :td
                                    :span class=user.status -> user.status
        
        :footer
            :p -> "© 2024 Minha Empresa"
```

### Componente com Estilos e Props

```orbis
@component ProductCard
    -> name: string
    -> price: number
    -> image: string = ""
    -> available: boolean = true
    
    :article class="product-card"
        :if image
            :div class="product-image"
                :img src=image alt=name
        :div class="product-info"
            :h3 -> name
            :p class="price" -> "R$ {price}"
            :if available
                :button class="buy" -> "Comprar"
            :else
                :span class="unavailable" -> "Indisponível"
    
    #style
        .product-card
            border: 1px solid #ddd
            border-radius: 8px
            overflow: hidden
            transition: transform 0.2s
        
        .product-card:hover
            transform: translateY(-4px)
            box-shadow: 0 4px 12px rgba(0,0,0,0.1)
        
        .product-image img
            width: 100%
            height: 200px
            object-fit: cover
        
        .product-info
            padding: 1rem
        
        .price
            font-size: 1.25rem
            font-weight: bold
            color: #27ae60
        
        .buy
            background: #3498db
            color: white
            border: none
            padding: 0.5rem 1rem
            border-radius: 4px
            cursor: pointer
        
        .unavailable
            color: #e74c3c
```

### Loop com Condicional

```orbis
@page products
:html
    :body
        :h1 -> "Catálogo de Produtos"
        
        :div class="filters"
            :select @change="handleFilter"
                :option value="all" -> "Todos"
                :option value="available" -> "Disponíveis"
                :option value="unavailable" -> "Indisponíveis"
        
        :div class="products-grid"
            ~each products as product
                :if product.price > 100
                    :ProductCard
                        name=product.name
                        price=product.price
                        image=product.image
                        available=product.inStock
```

---

## 📌 Guia de Referência Rápida

### Símbolos

| Símbolo | Uso | Exemplo |
|---------|-----|---------|
| `:` | Início de elemento | `:div`, `:p`, `:span` |
| `->` | Conteúdo de texto | `:p -> "texto"` |
| `=` | Atributo | `class="valor"`, `id="valor"` |
| `?if` | Condicional | `?if isActive` |
| `?unless` | Condicional negada | `?unless isAdmin` |
| `~each` | Loop | `~each items as item` |
| `~range` | Range | `~range 1 as i` |
| `~while` | Loop condicional | `~while count > 0` |
| `@` | Diretiva | `@page`, `@component` |
| `#` | Bloco de estilo | `#style` |
| `$` | Bloco de script | `$script` |
| `{ }` | Expressão | `{variable}`, `{a + b}` |

### Tags HTML Suportadas

- Estrutura: `html`, `head`, `body`, `header`, `nav`, `main`, `section`, `article`, `aside`, `footer`
- Texto: `h1-h6`, `p`, `span`, `div`, `strong`, `em`, `small`, `mark`
- Listas: `ul`, `ol`, `li`, `dl`, `dt`, `dd`
- Links: `a`
- Mídia: `img`, `video`, `audio`, `figure`, `figcaption`
- Formulários: `form`, `input`, `label`, `button`, `select`, `option`, `textarea`
- Tabelas: `table`, `thead`, `tbody`, `tr`, `th`, `td`
- Semânticas: `figure`, `figcaption`, `details`, `summary`

---

## 🤝 Contribuindo

1. Fork o repositório
2. Crie uma branch para sua feature (`git checkout -b feature/nova-feature`)
3. Commit suas mudanças (`git commit -m 'Add nova feature'`)
4. Push para a branch (`git push origin feature/nova-feature`)
5. Abra um Pull Request

---

## 🙏 Agradecimentos

Obrigado por usar OrbisML! Se tiver dúvidas ou sugestões, abra uma issue no GitHub.

---

## 📁 Estrutura de pastas

```text
src/compiler/                lexer, parser, árvore e gerador de HTML
src/cli/                     comandos do orbis
src/pages/                   página de teste
doc/                         guias da linguagem
examples/projects/locadora/  projeto de exemplo
dist/                        HTML gerado
```

---

## ❓ Perguntas frequentes

**Dá para instalar com `cargo install orbis-ml`?**
Ainda não. O pacote não está publicado no crates.io. Compile a partir deste repositório, como mostra **Instalação**.

**Qual é a extensão dos arquivos?**
`.obm`.

**Está pronta para produção?**
É a versão 1.0.0 de um projeto de estudo. Teste com o seu caso antes de depender dela.

---

## 📄 Licença

MIT, conforme declarado pelo autor. O arquivo `LICENSE` ainda não foi incluído no repositório.

---

<div align="center">

Feito por [Estevam Souza](https://www.estevamsouza.com.br)

</div>

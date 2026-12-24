# Getting Started com OrbisML

## O que é OrbisML?

OrbisML é uma linguagem de marcação moderna e expressiva para criar interfaces web. Ela combina a simplicidade de HTML com a poder de linguagens como JSX e Pug, oferecendo uma sintaxe limpa baseada em indentação.

## Instalação

### Pré-requisitos

- Rust 1.70 ou superior
- Cargo (incluído com Rust)

### Instalando via Cargo

```bash
cargo install orbis-ml
```

### Instalando via Git

```bash
git clone https://github.com/estevam5s/OrbisML.git
cd OrbisML
cargo install --path .
```

### Verificando a Instalação

```bash
orbis --version
```

## Criando Seu Primeiro Projeto

### Criar Novo Projeto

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

## Sintaxe Básica

### Elementos

Os elementos em OrbisML começam com `:` seguido do nome da tag:

```orbis
:div
    :h1 -> "Olá Mundo"
    :p -> "Bem-vindo ao OrbisML"
```

Compila para:

```html
<div>
    <h1>Olá Mundo</h1>
    <p>Bem-vindo ao OrbisML</p>
</div>
```

### Atributos

Atributos são definidos após o nome do elemento:

```orbis
:div class="container" id="main"
    :img src="image.jpg" alt="Foto"
```

### Propriedade de Texto

Use `->` para definir conteúdo de texto:

```orbis
:p -> "Este é um parágrafo"
:span -> nome_usuario
```

### Comentários

Comentários começam com `//`:

```orbis
// Este é um comentário
:div
    // Comentário dentro do elemento
    :p -> "Conteúdo"
```

## Executando o Projeto

### Modo Desenvolvimento

```bash
orbis dev
```

Inicia o servidor de desenvolvimento com hot reload.

### Build de Produção

```bash
orbis build
```

Compila os arquivos para a pasta `dist/`.

### Preview

```bash
orbis preview
```

Serve os arquivos compilados localmente.

## Próximos Passos

- [Sintaxe Completa](./syntax.md) - Aprenda toda a sintaxe
- [Componentes](./components.md) - Crie componentes reutilizáveis
- [Diretivas](./directives.md) - Controle de fluxo
- [Estilos](./styles.md) - Sistema de estilos
- [Scripts](./scripts.md) - Reatividade e estado

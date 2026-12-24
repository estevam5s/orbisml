# CLI OrbisML

## Visão Geral

O OrbisML CLI fornece comandos para criar, desenvolver e fazer build de projetos.

## Comandos

### orbis --version

Mostra a versão do OrbisML:

```bash
orbis --version
# Output: orbis-ml v1.0.0
```

### orbis create

Cria um novo projeto OrbisML:

```bash
orbis create nome-do-projeto
```

Opções:

```bash
orbis create meu-app --template basic
orbis create meu-app --template blog
orbis create meu-app --template dashboard
```

### orbis dev

Inicia o servidor de desenvolvimento com hot reload:

```bash
orbis dev
```

Opções:

```bash
orbis dev --port 3000      # Porta específica
orbis dev --host 0.0.0.0   # Host específico
orbis dev --open           # Abre no navegador automaticamente
```

### orbis build

Compila o projeto para produção:

```bash
orbis build
```

Opções:

```bash
orbis build --minify      # Minifica HTML/CSS/JS
orbis build --output dist  # Diretório de saída
orbis build --watch        # watching mode
```

### orbis preview

Serve os arquivos compilados localmente:

```bash
orbis preview
```

Opções:

```bash
orbis preview --port 4000
orbis preview --host 0.0.0.0
```

### orbis lint

Analisa o código em busca de problemas:

```bash
orbis lint
orbis lint --fix   # Corrige problemas automaticamente
```

### orbis update

Atualiza OrbisML para a versão mais recente:

```bash
orbis update
```

### orbis deploy

Faz deploy para plataformas suportadas:

```bash
orbis deploy --platform vercel
orbis deploy --platform netlify
orbis deploy --platform gh-pages
```

## Configuração

### orbis.config.js

Crie um arquivo de configuração na raiz do projeto:

```javascript
module.exports = {
  // Configurações do projeto
  name: "meu-projeto",
  version: "1.0.0",
  
  // Diretórios
  src: "src",
  dist: "dist",
  public: "public",
  
  // Opções de build
  build: {
    minify: false,
    sourceMap: false,
    target: "es2020",
  },
  
  // Servidor de desenvolvimento
  dev: {
    port: 3000,
    open: true,
  },
  
  // Aliases de importação
  aliases: {
    "@": "src",
    "@components": "src/components",
    "@pages": "src/pages",
  },
}
```

## Variáveis de Ambiente

### .env

Crie um arquivo `.env` para variáveis de ambiente:

```
PORT=3000
API_URL=https://api.exemplo.com
DEBUG=false
```

Uso no código:

```orbis
$script
    const apiUrl = process.env.API_URL
```

### .env.local

Variáveis locais que não são commitadas:

```
# Variáveis locais
MY_SECRET=valor_secreto
```

## Scripts npm

Adicione ao seu `package.json`:

```json
{
  "scripts": {
    "dev": "orbis dev",
    "build": "orbis build",
    "preview": "orbis preview",
    "lint": "orbis lint",
    "deploy": "orbis deploy"
  }
}
```

## Dicas

### Build Incremental

Para builds mais rápidos durante desenvolvimento:

```bash
orbis build --watch
```

### Debug

Ative o modo de debug:

```bash
DEBUG=orbis:* orbis dev
```

### Limpando Cache

Se tiver problemas de build:

```bash
rm -rf node_modules/.orbis
orbis build
```

---

## Referência Rápida

| Comando | Descrição |
|---------|-----------|
| `orbis --version` | Versão do CLI |
| `orbis create <nome>` | Criar projeto |
| `orbis dev` | Servidor dev |
| `orbis build` | Build produção |
| `orbis preview` | Preview build |
| `orbis lint` | Analisar código |
| `orbis update` | Atualizar |
| `orbis deploy` | Deploy |

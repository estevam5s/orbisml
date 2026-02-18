# API OrbisML

## Visão Geral

Esta referência documenta a API pública do compilador OrbisML para uso em ferramentas e integrações.

## Compilador

### `orbis.compile(source: string): CompileResult`

Compila código fonte OrbisML para HTML:

```javascript
const result = orbis.compile(`
    @page index
        :div -> "Olá Mundo"
`);

console.log(result.html);
```

### `orbis.compileFile(path: string): CompileResult`

Compila um arquivo `.obm`:

```javascript
const result = orbis.compileFile('./src/pages/index.obm');
```

### `orbis.compileDirectory(dir: string): CompileResult[]`

Compila todos os arquivos em um diretório:

```javascript
const results = orbis.compileDirectory('./src/pages');
```

## CompileResult

O resultado da compilação:

```typescript
interface CompileResult {
  html: string;
  css: string;
  js: string;
  ast: AST;
  errors: CompileError[];
  warnings: CompileWarning[];
}
```

## AST (Abstract Syntax Tree)

### Nodes

#### PageNode

```typescript
interface PageNode {
  type: 'page';
  name: string;
  props: PropDefinition[];
  children: Node[];
  style: StyleBlockNode | null;
  script: ScriptBlockNode | null;
  components: ComponentNode[];
  layout: string | null;
}
```

#### ComponentNode

```typescript
interface ComponentNode {
  type: 'component';
  name: string;
  props: PropDefinition[];
  children: Node[];
  style: StyleBlockNode | null;
  script: ScriptBlockNode | null;
  slots: SlotDefinition[];
  extends: string | null;
}
```

#### ElementNode

```typescript
interface ElementNode {
  type: 'element';
  tag: string;
  attributes: AttributeNode[];
  children: Node[];
  events: EventHandlerNode[];
  id: string | null;
  classes: string[];
}
```

#### PropDefinition

```typescript
interface PropDefinition {
  name: string;
  propType: PropType;
  optional: boolean;
  default: string | null;
}

type PropType = 'String' | 'Number' | 'Boolean' | 'Array' | 'Object' | 'Function' | 'Any';
```

## Configuração

### CompileOptions

```typescript
interface CompileOptions {
  minify: boolean;
  sourceMap: boolean;
  target: CompileTarget;
  outputDir: string;
}

type CompileTarget = 'html' | 'html-ssr' | 'ssg';
```

### Exemplo de Uso

```javascript
const { Compiler } = require('orbis-ml');

const compiler = new Compiler({
  minify: true,
  sourceMap: true,
  target: 'html',
  outputDir: './dist'
});

const result = compiler.compileFile('./src/index.obm');
```

## Plugin API

### Criando Plugins

```javascript
function myPlugin(orbis) {
  // Called before compilation
  orbis.on('beforeCompile', (context) => {
    console.log('Compiling:', context.source);
  });
  
  // Called after compilation
  orbis.on('afterCompile', (result) => {
    console.log('Compiled:', result.html.length, 'bytes');
  });
  
  // Transform AST
  orbis.transform('ast', (ast) => {
    // Modify AST
    return ast;
  });
  
  // Transform output
  orbis.transform('html', (html) => {
    // Modify HTML
    return html;
  });
}

module.exports = myPlugin;
```

### Registrando Plugins

```javascript
// orbis.config.js
module.exports = {
  plugins: [
    require('./plugins/my-plugin')
  ]
};
```

## Tipos TypeScript

### Instalação

```bash
npm install --save-dev @orbis-ml/types
```

### Uso

```typescript
import { PageNode, ComponentNode, ElementNode } from '@orbis-ml/types';

function processPage(page: PageNode) {
  console.log('Page name:', page.name);
  console.log('Children:', page.children.length);
}
```

## Errors

### CompileError

```typescript
interface CompileError {
  code: string;
  message: string;
  line: number;
  column: number;
  source: string;
}
```

### Códigos de Erro

| Código | Descrição |
|--------|-----------|
| E0001 | Erro léxico |
| E0002 | Erro sintático |
| E0003 | Erro semântico |
| E0004 | Arquivo não encontrado |
| E0005 | Módulo não encontrado |

## Exemplo: Usando a API

```javascript
const { Compiler } = require('orbis-ml');
const fs = require('fs');
const path = require('path');

async function build() {
  const compiler = new Compiler({
    minify: true,
    outputDir: './dist'
  });
  
  const pagesDir = './src/pages';
  const files = fs.readdirSync(pagesDir);
  
  for (const file of files) {
    if (file.endsWith('.obm')) {
      const inputPath = path.join(pagesDir, file);
      const result = compiler.compileFile(inputPath);
      
      if (result.errors.length > 0) {
        console.error(`Erro em ${file}:`, result.errors);
        continue;
      }
      
      const outputName = file.replace('.obm', '.html');
      fs.writeFileSync(
        path.join(compiler.options.outputDir, outputName),
        result.html
      );
      
      console.log(`✓ ${file} -> ${outputName}`);
    }
  }
}

build();
```

---

## Links

- [GitHub](https://github.com/estevam5s/OrbisML)
- [Documentação](./getting-started.md)
- [Exemplos](../examples/)

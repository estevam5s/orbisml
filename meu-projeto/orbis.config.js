export default {
  entry: './src/pages',
  output: './dist',
  components: './src/components',
  build: {
    target: 'es2020',
    minify: true
  },
  devServer: {
    port: 3000,
    hot: true
  }
};

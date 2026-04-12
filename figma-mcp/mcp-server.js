#!/usr/bin/env node
/**
 * Figma MCP (Model Context Protocol) Server
 * 
 * Enables AI agents to interact with Figma designs
 * for design-to-code generation and atomic design system sync
 */

const { Server } = require('@modelcontextprotocol/sdk/server/index.js');
const { StdioServerTransport } = require('@modelcontextprotocol/sdk/server/stdio.js');
const {
  CallToolRequestSchema,
  ListToolsRequestSchema,
} = require('@modelcontextprotocol/sdk/types.js');

// Figma API integration
const FIGMA_API_BASE = 'https://api.figma.com/v1';
const FIGMA_TOKEN = process.env.FIGMA_TOKEN;

class FigmaMCPServer {
  constructor() {
    this.server = new Server(
      {
        name: 'figma-portfolio-mcp',
        version: '1.0.0',
      },
      {
        capabilities: {
          tools: {},
        },
      }
    );

    this.setupToolHandlers();
    
    // Error handling
    this.server.onerror = (error) => console.error('[MCP Error]', error);
    process.on('SIGINT', async () => {
      await this.server.close();
      process.exit(0);
    });
  }

  setupToolHandlers() {
    // List available tools
    this.server.setRequestHandler(ListToolsRequestSchema, async () => {
      return {
        tools: [
          {
            name: 'get_file',
            description: 'Get a Figma file by key',
            inputSchema: {
              type: 'object',
              properties: {
                file_key: {
                  type: 'string',
                  description: 'Figma file key',
                },
              },
              required: ['file_key'],
            },
          },
          {
            name: 'get_components',
            description: 'Get all components from a Figma file',
            inputSchema: {
              type: 'object',
              properties: {
                file_key: {
                  type: 'string',
                  description: 'Figma file key',
                },
              },
              required: ['file_key'],
            },
          },
          {
            name: 'export_node',
            description: 'Export a node as SVG/PNG',
            inputSchema: {
              type: 'object',
              properties: {
                file_key: {
                  type: 'string',
                  description: 'Figma file key',
                },
                node_id: {
                  type: 'string',
                  description: 'Node ID to export',
                },
                format: {
                  type: 'string',
                  enum: ['svg', 'png', 'jpg'],
                  description: 'Export format',
                },
              },
              required: ['file_key', 'node_id'],
            },
          },
          {
            name: 'sync_design_tokens',
            description: 'Sync design tokens to code',
            inputSchema: {
              type: 'object',
              properties: {
                file_key: {
                  type: 'string',
                  description: 'Figma file key with tokens',
                },
                output_path: {
                  type: 'string',
                  description: 'Path to write tokens',
                },
              },
              required: ['file_key', 'output_path'],
            },
          },
          {
            name: 'generate_component_code',
            description: 'Generate component code from Figma design',
            inputSchema: {
              type: 'object',
              properties: {
                file_key: {
                  type: 'string',
                  description: 'Figma file key',
                },
                node_id: {
                  type: 'string',
                  description: 'Component node ID',
                },
                framework: {
                  type: 'string',
                  enum: ['svelte', 'leptos', 'react'],
                  description: 'Target framework',
                },
              },
              required: ['file_key', 'node_id', 'framework'],
            },
          },
        ],
      };
    });

    // Handle tool calls
    this.server.setRequestHandler(CallToolRequestSchema, async (request) => {
      const { name, arguments: args } = request.params;

      try {
        switch (name) {
          case 'get_file':
            return await this.getFile(args.file_key);
          
          case 'get_components':
            return await this.getComponents(args.file_key);
          
          case 'export_node':
            return await this.exportNode(args.file_key, args.node_id, args.format || 'svg');
          
          case 'sync_design_tokens':
            return await this.syncDesignTokens(args.file_key, args.output_path);
          
          case 'generate_component_code':
            return await this.generateComponentCode(
              args.file_key,
              args.node_id,
              args.framework
            );
          
          default:
            throw new Error(`Unknown tool: ${name}`);
        }
      } catch (error) {
        return {
          content: [
            {
              type: 'text',
              text: `Error: ${error.message}`,
            },
          ],
          isError: true,
        };
      }
    });
  }

  async getFile(fileKey) {
    const response = await fetch(`${FIGMA_API_BASE}/files/${fileKey}`, {
      headers: { 'X-Figma-Token': FIGMA_TOKEN },
    });
    
    const data = await response.json();
    
    return {
      content: [
        {
          type: 'text',
          text: JSON.stringify(data, null, 2),
        },
      ],
    };
  }

  async getComponents(fileKey) {
    const response = await fetch(`${FIGMA_API_BASE}/files/${fileKey}/components`, {
      headers: { 'X-Figma-Token': FIGMA_TOKEN },
    });
    
    const data = await response.json();
    
    return {
      content: [
        {
          type: 'text',
          text: JSON.stringify(data, null, 2),
        },
      ],
    };
  }

  async exportNode(fileKey, nodeId, format) {
    // Get export URL
    const response = await fetch(
      `${FIGMA_API_BASE}/images/${fileKey}?ids=${nodeId}&format=${format}`,
      { headers: { 'X-Figma-Token': FIGMA_TOKEN } }
    );
    
    const data = await response.json();
    
    return {
      content: [
        {
          type: 'text',
          text: JSON.stringify(data, null, 2),
        },
      ],
    };
  }

  async syncDesignTokens(fileKey, outputPath) {
    // Get styles from Figma
    const response = await fetch(
      `${FIGMA_API_BASE}/files/${fileKey}/styles`,
      { headers: { 'X-Figma-Token': FIGMA_TOKEN } }
    );
    
    const data = await response.json();
    
    // Convert to design tokens format
    const tokens = this.convertToDesignTokens(data);
    
    // Write to file
    const fs = require('fs');
    fs.writeFileSync(outputPath, JSON.stringify(tokens, null, 2));
    
    return {
      content: [
        {
          type: 'text',
          text: `Design tokens synced to ${outputPath}`,
        },
      ],
    };
  }

  convertToDesignTokens(figmaStyles) {
    const tokens = {
      color: {},
      typography: {},
      spacing: {},
    };
    
    // Process Figma styles into tokens
    for (const style of figmaStyles.meta?.styles || []) {
      // Convert based on style type
      if (style.style_type === 'FILL') {
        tokens.color[style.name] = {
          value: style.color,
          type: 'color',
        };
      }
    }
    
    return tokens;
  }

  async generateComponentCode(fileKey, nodeId, framework) {
    // Get node details
    const response = await fetch(`${FIGMA_API_BASE}/files/${fileKey}/nodes?ids=${nodeId}`, {
      headers: { 'X-Figma-Token': FIGMA_TOKEN },
    });
    
    const data = await response.json();
    const node = data.nodes[nodeId];
    
    // Generate code based on framework
    let code = '';
    switch (framework) {
      case 'svelte':
        code = this.generateSvelteComponent(node);
        break;
      case 'leptos':
        code = this.generateLeptosComponent(node);
        break;
      case 'react':
        code = this.generateReactComponent(node);
        break;
    }
    
    return {
      content: [
        {
          type: 'text',
          text: code,
        },
      ],
    };
  }

  generateSvelteComponent(node) {
    // Generate Svelte component from Figma node
    return `<script>
  // ${node.document.name}
  export let props = {};
</script>

<div class="${node.document.name.toLowerCase().replace(/\s+/g, '-')}">
  <!-- Component content -->
</div>

<style>
  /* Styles from Figma */
</style>`;
  }

  generateLeptosComponent(node) {
    // Generate Leptos (Rust) component
    return `use leptos::*;

#[component]
pub fn ${node.document.name.replace(/\s+/g, '')}() -> impl IntoView {
  view! {
    <div class="${node.document.name.toLowerCase().replace(/\s+/g, '-')}">
      {/* Component content */}
    </div>
  }
}`;
  }

  generateReactComponent(node) {
    // Generate React component
    return `import React from 'react';

export const ${node.document.name.replace(/\s+/g, '')} = (props) => {
  return (
    <div className="${node.document.name.toLowerCase().replace(/\s+/g, '-')}">
      {/* Component content */}
    </div>
  );
};`;
  }

  async run() {
    const transport = new StdioServerTransport();
    await this.server.connect(transport);
    console.error('Figma MCP server running on stdio');
  }
}

// Run server
const server = new FigmaMCPServer();
server.run().catch(console.error);

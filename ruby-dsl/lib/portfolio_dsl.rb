#!/usr/bin/env ruby
# frozen_string_literal: true

# Portfolio Ruby DSL
# Headless content management with REPL
#
# Usage:
#   ./bin/portfolio-repl
#   portfolio> page :home do
#   portfolio>   section :hero
#   portfolio> end

require 'json'
require 'net/http'
require 'uri'

module PortfolioDSL
  # Domain-specific language for portfolio management
  class DSL
    attr_reader :config, :pages, :current_page, :sections
    
    def initialize(api_base: 'http://localhost:3000/api/v1')
      @api_base = api_base
      @config = {}
      @pages = {}
      @sections = []
      @current_page = nil
    end
    
    # Define site-wide configuration
    def config(&block)
      config_dsl = ConfigDSL.new
      config_dsl.instance_eval(&block) if block_given?
      @config = config_dsl.to_h
      puts "📋 Configuration updated"
    end
    
    # Define a new page
    def page(id, &block)
      page_dsl = PageDSL.new(id)
      page_dsl.instance_eval(&block) if block_given?
      @pages[id] = page_dsl
      @current_page = page_dsl
      puts "📄 Page defined: #{id}"
      page_dsl
    end
    
    # Define a reusable section
    def section(id, &block)
      section_dsl = SectionDSL.new(id)
      section_dsl.instance_eval(&block) if block_given?
      @sections << section_dsl
      puts "🧩 Section defined: #{id}"
      section_dsl
    end
    
    # Deploy to environment
    def deploy(env = :production)
      puts "🚀 Deploying to #{env}..."
      
      # Sync with backend
      sync_config
      sync_pages
      
      puts "✅ Deployment complete!"
    end
    
    # Preview changes
    def preview
      puts "🔍 Opening preview..."
      system("open http://localhost:8080")
    end
    
    # Animation engine control
    def animation(engine)
      puts "🎨 Switching to #{engine} animation engine"
      
      uri = URI("#{@api_base}/animation/engine")
      req = Net::HTTP::Post.new(uri, 'Content-Type' => 'application/json')
      req.body = { engine: engine }.to_json
      
      res = Net::HTTP.start(uri.hostname, uri.port) do |http|
        http.request(req)
      end
      
      puts res.code == '200' ? "✅ Animation engine updated" : "❌ Failed: #{res.body}"
    end
    
    # Compile and load shader
    def shader(name, type:, source:)
      puts "✨ Compiling #{name} shader..."
      
      uri = URI("#{@api_base}/animation/shader")
      req = Net::HTTP::Post.new(uri, 'Content-Type' => 'application/json')
      req.body = {
        name: name,
        type: type,
        lua_source: source,
        uniforms: {}
      }.to_json
      
      res = Net::HTTP.start(uri.hostname, uri.port) do |http|
        http.request(req)
      end
      
      if res.code == '200'
        result = JSON.parse(res.body)
        puts "✅ Shader compiled: #{result['data']['shader_id']}"
      else
        puts "❌ Shader compilation failed"
      end
    end
    
    # Hot reload (development only)
    def reload!
      puts "🔄 Hot reloading..."
      # Trigger frontend refresh via WebSocket
    end
    
    # Generate static export
    def export(path: './dist')
      puts "📦 Exporting static site to #{path}..."
      # Generate static HTML
    end
    
    private
    
    def sync_config
      return if @config.empty?
      
      uri = URI("#{@api_base}/admin/config")
      req = Net::HTTP::Patch.new(uri, 'Content-Type' => 'application/json')
      req.body = @config.to_json
      
      Net::HTTP.start(uri.hostname, uri.port) do |http|
        http.request(req)
      end
    end
    
    def sync_pages
      @pages.each do |id, page|
        # Sync page with backend
        puts "  Syncing page: #{id}"
      end
    end
  end
  
  # Configuration DSL
  class ConfigDSL
    def initialize
      @config = {}
    end
    
    def theme(name)
      @config[:theme] = name
    end
    
    def animation_engine(engine)
      @config[:animation_engine] = engine
    end
    
    def enable_gpu(bool)
      @config[:gpu_enabled] = bool
    end
    
    def seo(&block)
      seo = SEODSL.new
      seo.instance_eval(&block)
      @config[:seo] = seo.to_h
    end
    
    def social(&block)
      social = SocialDSL.new
      social.instance_eval(&block)
      @config[:social] = social.to_h
    end
    
    def to_h
      @config
    end
  end
  
  # Page DSL
  class PageDSL
    attr_reader :id, :title, :description, :sections
    
    def initialize(id)
      @id = id
      @title = nil
      @description = nil
      @sections = []
      @route = nil
    end
    
    def title(text)
      @title = text
    end
    
    def description(text)
      @description = text
    end
    
    def route(path)
      @route = path
    end
    
    def section(type, &block)
      section = PageSectionDSL.new(type)
      section.instance_eval(&block) if block_given?
      @sections << section
      section
    end
    
    def to_h
      {
        id: @id,
        title: @title,
        description: @description,
        route: @route,
        sections: @sections.map(&:to_h)
      }
    end
  end
  
  # Page Section DSL
  class PageSectionDSL
    def initialize(type)
      @type = type
      @layout = nil
      @content = {}
      @animation = {}
      @data_source = nil
    end
    
    def layout(name)
      @layout = name
    end
    
    def content(&block)
      content_dsl = ContentDSL.new
      content_dsl.instance_eval(&block)
      @content = content_dsl.to_h
    end
    
    def data_source(source)
      @data_source = source
    end
    
    def animation(name, **options)
      @animation = { name: name, **options }
    end
    
    def to_h
      {
        type: @type,
        layout: @layout,
        content: @content,
        data_source: @data_source,
        animation: @animation
      }
    end
  end
  
  # Content DSL
  class ContentDSL
    def initialize
      @content = {}
    end
    
    def headline(text)
      @content[:headline] = text
    end
    
    def subhead(text)
      @content[:subhead] = text
    end
    
    def body(text)
      @content[:body] = text
    end
    
    def cta(label, href:)
      @content[:cta] = { label: label, href: href }
    end
    
    def image(src, alt:)
      @content[:image] = { src: src, alt: alt }
    end
    
    def to_h
      @content
    end
  end
  
  # SEO DSL
  class SEODSL
    def initialize
      @seo = {}
    end
    
    def title(text); @seo[:title] = text; end
    def description(text); @seo[:description] = text; end
    def image(url); @seo[:image] = url; end
    def twitter(site); @seo[:twitter_site] = site; end
    def to_h; @seo; end
  end
  
  # Social DSL
  class SocialDSL
    def initialize
      @social = {}
    end
    
    def github(url); @social[:github] = url; end
    def twitter(url); @social[:twitter] = url; end
    def linkedin(url); @social[:linkedin] = url; end
    def email(address); @social[:email] = address; end
    def to_h; @social; end
  end
  
  # Section DSL for reusable components
  class SectionDSL
    attr_reader :id, :component
    
    def initialize(id)
      @id = id
      @component = nil
      @props = {}
    end
    
    def component(name)
      @component = name
    end
    
    def props(**hash)
      @props.merge!(hash)
    end
    
    def to_h
      { id: @id, component: @component, props: @props }
    end
  end
end

# REPL Interactive Shell
module PortfolioDSL
  class REPL
    def initialize
      @dsl = DSL.new
      @history = []
    end
    
    def start
      puts_banner
      
      loop do
        print "portfolio> "
        input = gets&.chomp
        break if input.nil? || input.strip == 'exit'
        
        @history << input
        
        begin
          result = @dsl.instance_eval(input)
          puts "=> #{result.inspect}" unless result.nil?
        rescue => e
          puts "❌ Error: #{e.message}"
        end
      end
      
      puts "\n👋 Goodbye!"
    end
    
    def puts_banner
      puts <<~BANNER
        ╔═══════════════════════════════════════════════════════════════╗
        ║     Portfolio DSL REPL - Headless Content Management         ║
        ║                                                               ║
        ║  Commands:                                                    ║
        ║    page :home { ... }     - Define a page                    ║
        ║    section :hero { ... }  - Define a section                 ║
        ║    config { ... }         - Site configuration               ║
        ║    animation :gsap        - Switch animation engine          ║
        ║    deploy                 - Deploy to production             ║
        ║    preview                - Open preview                     ║
        ║    export                 - Generate static site             ║
        ║                                                               ║
        ║  Type 'exit' to quit                                        ║
        ╚═══════════════════════════════════════════════════════════════╝
        
      BANNER
    end
  end
end

# Auto-start REPL if run directly
if __FILE__ == $0
  PortfolioDSL::REPL.new.start
end

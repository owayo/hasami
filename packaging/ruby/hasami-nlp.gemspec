# frozen_string_literal: true

Gem::Specification.new do |spec|
  spec.name = 'hasami-nlp'
  spec.version = ENV.fetch('VERSION')
  spec.platform = Gem::Platform.new(ENV.fetch('GEM_PLATFORM'))
  spec.authors = ['owayo']
  spec.summary = 'Japanese morphological analysis with the hasami CLI'
  spec.homepage = 'https://github.com/owayo/hasami'
  spec.licenses = %w[MIT NAIST-2003 Apache-2.0 BSD-3-Clause]
  spec.metadata = { 'source_code_uri' => spec.homepage, 'rubygems_mfa_required' => 'true' }
  spec.required_ruby_version = '>= 3.1'
  spec.bindir = 'exe'
  spec.executables = ['hasami']
  binary = spec.platform.os == 'mingw' ? 'hasami.exe' : 'hasami'
  spec.files = %W[exe/hasami libexec/#{binary} LICENSE LICENSE-APACHE-2.0 THIRD_PARTY_LICENSES.md builtin_exceptions.NOTICE]
end

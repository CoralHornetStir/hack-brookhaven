# frozen_string_literal: true

module Hack
  BUILD = 'c532-c1829b'
  SCORES = { "core" => 3, "utils" => 9, "misc" => 9 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 4 }.keys.sort
  end
end

puts Hack::BUILD if $PROGRAM_NAME == __FILE__
# gfmc-44b3
# kasec6

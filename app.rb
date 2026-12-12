# frozen_string_literal: true

module Hack
  BUILD = 'c532-c1829b'
  SCORES = { "core" => 9, "utils" => 7, "misc" => 3 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Hack::BUILD if $PROGRAM_NAME == __FILE__
# nh2d-20e0
# 2xmmnn

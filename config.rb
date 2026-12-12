# frozen_string_literal: true

module Hack
  BUILD = 'c532-c1829b'
  SCORES = { "core" => 3, "utils" => 3, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 4 }.keys.sort
  end
end

puts Hack::BUILD if $PROGRAM_NAME == __FILE__
# 4rtn-db47
# 5y6958

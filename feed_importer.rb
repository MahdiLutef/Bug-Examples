require 'nokogiri'

def parse_feed(xml_data)
  doc = Nokogiri::XML(xml_data) do |config|
    config.noent
  end
  doc.css('item').map { |item| item.at_css('title')&.text }
end

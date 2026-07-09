using System.Xml;

public class SearchService
{
    public XmlNodeList FindUser(XmlDocument doc, string username)
    {
        string xpath = $"//user[username/text()='{username}']";
        return doc.SelectNodes(xpath);
    }
}

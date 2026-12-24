// The functions of AutoWikiBrowser that modules use most, written again for WikiManitas, so that such a module
// also works without AutoWikiBrowser. `module.ps1` puts this below a C# module that does not refer to WikiFunctions.dll.
// Old compilers must be able to read it: C# 5, so no $"..." and no => for whole functions.
namespace WikiFunctions
{
    using System;
    using System.Collections.Generic;
    using System.Linq;
    using System.Text.RegularExpressions;

    public static class Tools
    {
        /// The positions of the | between the parameters of a template; not those in links, comments and other templates.
        static List<int> Bars(string call)
        {
            var bars = new List<int>();
            int depth = 0;
            for (int i = 0; i < call.Length; i++)
            {
                string two = i + 1 < call.Length ? call.Substring(i, 2) : "";
                Match skip = Regex.Match(call.Substring(i, Math.Min(12, call.Length - i)), @"^(?:<!--|<nowiki\s*>|<pre\s*>|<math\s*>)", RegexOptions.IgnoreCase);
                if (skip.Success)
                {
                    string end = skip.Value == "<!--" ? "-->" : "</" + skip.Value.Trim('<', '>', ' ') + ">";
                    int e = call.IndexOf(end, i, StringComparison.OrdinalIgnoreCase);
                    if (e >= 0) i = e + end.Length - 1;
                }
                else if (two == "{{" || two == "[[") { depth++; i++; }
                else if (two == "}}" || two == "]]") { depth--; i++; }
                else if (call[i] == '|' && depth == 1) bars.Add(i);
            }
            return bars;
        }

        sealed class Part
        {
            public string Text;                    // everything after the |
            public int Equal;                      // where the = is, or -1
            public string Name { get { return Equal < 0 ? "" : Bare(Text.Substring(0, Equal)); } }
            public string Value { get { return Text.Substring(Equal + 1).Trim(); } }
        }

        static string Bare(string s) { return Regex.Replace(s, "<!--.*?-->", "", RegexOptions.Singleline).Trim(); }

        /// Splits a template in what is before the first |, its parameters, and the }} at the end.
        static List<Part> Parts(string call, out string head, out string tail)
        {
            int end = call.LastIndexOf("}}", StringComparison.Ordinal);
            if (end < 0) end = call.Length;
            List<int> bars = Bars(call).Where(b => b < end).ToList();
            head = call.Substring(0, bars.Count > 0 ? bars[0] : end);
            tail = call.Substring(end);
            var parts = new List<Part>();
            for (int n = 0; n < bars.Count; n++)
            {
                int from = bars[n] + 1, to = n + 1 < bars.Count ? bars[n + 1] : end;
                string text = call.Substring(from, to - from);
                // An = in a comment is not the = of the parameter.
                string masked = Regex.Replace(text, "<!--.*?-->", m => new string(' ', m.Length), RegexOptions.Singleline);
                Match name = Regex.Match(masked, @"^[^={}\[\]<>]*=");
                parts.Add(new Part { Text = text, Equal = name.Success ? name.Length - 1 : -1 });
            }
            return parts;
        }

        static string Join(string head, IEnumerable<Part> parts, string tail)
        {
            return head + string.Concat(parts.Select(p => "|" + p.Text)) + tail;
        }

        static bool Same(string a, string b, bool ignoreCase)
        {
            return string.Equals(a, b, ignoreCase ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal);
        }

        public static string GetTemplateParameterValue(string templateCall, string parameter) { return GetTemplateParameterValue(templateCall, parameter, false); }
        public static string GetTemplateParameterValue(string templateCall, string parameter, bool caseInsensitive)
        {
            string head, tail;
            Part p = Parts(templateCall, out head, out tail).FirstOrDefault(x => x.Equal >= 0 && Same(x.Name, parameter, caseInsensitive));
            return p == null ? "" : p.Value;
        }

        public static List<string> GetTemplateParametersValues(string templateCall, List<string> parameters)
        {
            return parameters.Select(p => GetTemplateParameterValue(templateCall, p)).ToList();
        }

        public static string SetTemplateParameterValue(string templateCall, string parameter, string newValue) { return SetTemplateParameterValue(templateCall, parameter, newValue, false); }
        public static string SetTemplateParameterValue(string templateCall, string parameter, string newValue, bool prependSpace)
        {
            string changed = UpdateTemplateParameterValue(templateCall, parameter, newValue, prependSpace);
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            return parts.Any(p => p.Name == parameter) ? changed : AppendParameterToTemplate(templateCall, parameter, newValue);
        }

        public static string UpdateTemplateParameterValue(string templateCall, string parameter, string newValue) { return UpdateTemplateParameterValue(templateCall, parameter, newValue, false); }
        public static string UpdateTemplateParameterValue(string templateCall, string parameter, string newValue, bool prependSpace)
        {
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            foreach (Part p in parts.Where(x => x.Equal >= 0 && x.Name == parameter))
            {
                string old = p.Text.Substring(p.Equal + 1);
                // The spaces around the value stay as they were.
                string before = old.Trim().Length == 0 ? "" : old.Substring(0, old.Length - old.TrimStart().Length);
                string after = old.Trim().Length == 0 ? old : old.Substring(old.TrimEnd().Length);
                p.Text = p.Text.Substring(0, p.Equal + 1) + (prependSpace && before == "" ? " " : before) + newValue + after;
            }
            return Join(head, parts, tail);
        }

        public static string AppendParameterToTemplate(string templateCall, string parameter, string newValue)
        {
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            int end = templateCall.Length - tail.Length;
            string body = templateCall.Substring(0, end), kept = body.TrimEnd();
            string bar = " | ";
            // The same layout as the other parameters: each on its own line, or close together.
            if (Regex.Matches(templateCall, @"\n\s*\|").Count > 1) bar = "\n|";
            else if (parts.Count > 2 && !Regex.IsMatch(body, @"\s\|")) bar = "|";
            return kept + bar + parameter + "=" + newValue + body.Substring(kept.Length) + tail;
        }

        public static string RemoveTemplateParameter(string templateCall, string parameter) { return RemoveTemplateParameter(templateCall, parameter, false); }
        public static string RemoveTemplateParameter(string templateCall, string parameter, bool removeLastMatch)
        {
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            Part p = removeLastMatch ? parts.LastOrDefault(x => x.Name == parameter) : parts.FirstOrDefault(x => x.Name == parameter);
            if (p == null || parameter == "") return templateCall;
            // Without the last parameter the }} must not end up on the line of the one before it.
            string space = p == parts.Last() ? p.Text.Substring(p.Text.TrimEnd().Length) : "";
            parts.Remove(p);
            if (space.Contains("\n") && parts.Count > 0 && !parts.Last().Text.EndsWith("\n")) parts.Last().Text += space;
            return Join(head, parts, tail);
        }
        public static string RemoveTemplateParameter(string articleText, string templateName, string parameter)
        {
            return NestedTemplateRegex(templateName).Replace(articleText, m => RemoveTemplateParameter(m.Value, parameter));
        }
        public static string RemoveTemplateParameters(string templateCall, List<string> parameters)
        {
            foreach (string p in parameters) templateCall = RemoveTemplateParameter(templateCall, p);
            return templateCall;
        }

        /// Of a parameter that is there twice, the copy without a value goes, or the first of two that are the same.
        public static string RemoveDuplicateTemplateParameters(string templateCall)
        {
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            foreach (IGrouping<string, Part> g in parts.Where(p => p.Name != "").GroupBy(p => p.Name).ToList())
            {
                List<Part> left = g.ToList();
                foreach (Part p in g)
                    if (left.Count > 1 && (p.Value == "" || left.Any(o => o != p && o.Value == p.Value))) { left.Remove(p); parts.Remove(p); }
            }
            return Join(head, parts, tail);
        }

        public static string RenameTemplateParameter(string templateCall, string oldParameter, string newParameter)
        {
            return RenameTemplateParameter(templateCall, new List<string> { oldParameter }, newParameter);
        }
        public static string RenameTemplateParameter(string templateCall, List<string> oldParameters, string newParameter)
        {
            return RenameTemplateParameter(templateCall, oldParameters.Distinct().ToDictionary(o => o, o => newParameter));
        }
        public static string RenameTemplateParameter(string templateCall, Dictionary<string, string> parameters)
        {
            string head, tail;
            List<Part> parts = Parts(templateCall, out head, out tail);
            foreach (Part p in parts)
            {
                string to;
                if (p.Equal < 0 || !parameters.TryGetValue(p.Name, out to)) continue;
                string masked = Regex.Replace(p.Text.Substring(0, p.Equal), "<!--.*?-->", m => new string(' ', m.Length), RegexOptions.Singleline);
                int at = masked.IndexOf(p.Name, StringComparison.Ordinal);
                if (at >= 0) p.Text = p.Text.Substring(0, at) + to + p.Text.Substring(at + p.Name.Length);
            }
            return Join(head, parts, tail);
        }

        public static int GetTemplateArgumentCount(string templateCall) { return GetTemplateArgumentCount(templateCall, false); }
        public static int GetTemplateArgumentCount(string templateCall, bool populatedNamedOnly)
        {
            string head, tail;
            return Parts(templateCall, out head, out tail).Count(p => !populatedNamedOnly || (p.Name != "" && p.Value != ""));
        }

        public static string GetTemplateName(string templateCall)
        {
            Match m = Regex.Match(Bare(templateCall), @"^\{\{([^{}|]*)");
            string name = Regex.Replace(m.Groups[1].Value, @"[\s_]+", " ").Trim();
            return Regex.Replace(name, @"^:?\s*(?:Template|Sjabloon|Msg)\s*:\s*", "", RegexOptions.IgnoreCase);
        }

        public static Regex NestedTemplateRegex(string templateName) { return NestedTemplateRegex(templateName, false); }
        public static Regex NestedTemplateRegex(string templateName, bool compiled)
        {
            return string.IsNullOrEmpty(templateName) ? null : NestedTemplateRegex(new List<string> { templateName }, compiled);
        }
        public static Regex NestedTemplateRegex(IEnumerable<string> templateNames) { return NestedTemplateRegex(templateNames, false); }
        /// Finds these templates, with everything in them. Group 1 is the start, group 2 the name and group 3 the rest.
        public static Regex NestedTemplateRegex(IEnumerable<string> templateNames, bool compiled)
        {
            string names = string.Join("|", templateNames.Where(n => n.Trim() != "").Select(n => Regex.Replace(FirstLetterCaseInsensitive(n.Trim()), @"(?:\\ |_)+", @"[\s_]+")).ToArray());
            if (names == "") return null;
            const string comment = @"(?:[\s_]*(?:<!--(?>.*?-->)|⌊⌊⌊⌊\d+⌋⌋⌋⌋))*[\s_]*";
            const string inside = @"(?>[^{}]+|\{(?<open>)|\}(?<-open>))*?(?(open)(?!))";
            return new Regex(@"(\{\{[\s_]*(?::?[\s_]*(?:[Tt]emplate|[Ss]jabloon|[Mm]sg)[\s_]*:[\s_]*)?" + comment + ")(" + names + ")(" + comment + @"(?:\|" + inside + @")?\}\})",
                RegexOptions.Singleline | (compiled ? RegexOptions.Compiled : RegexOptions.None));
        }

        /// A pattern in which the first letter may be a capital or not.
        public static string FirstLetterCaseInsensitive(string input)
        {
            if (string.IsNullOrEmpty(input)) return "";
            string rest = Regex.Escape(input.Substring(1)), up = char.ToUpper(input[0]).ToString(), low = char.ToLower(input[0]).ToString();
            return (up == low ? Regex.Escape(input.Substring(0, 1)) : "[" + up + low + "]") + rest;
        }
        public static string TurnFirstToUpper(string input) { return string.IsNullOrEmpty(input) ? "" : char.ToUpper(input[0]) + input.Substring(1); }
        public static string TurnFirstToLower(string input) { return string.IsNullOrEmpty(input) ? "" : char.ToLower(input[0]) + input.Substring(1); }

        public static bool IsRedirect(string articleText)
        {
            string text = Regex.Replace(articleText, @"<nowiki>.*?</nowiki>|<!--.*?-->", "", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            return Regex.IsMatch(text, @"^[ \t]*#(?:redirect|doorverwijzing)\s*:?\s*\[\[[^\[\]]+\]\]", RegexOptions.IgnoreCase | RegexOptions.Multiline);
        }

        /// The introduction first, then each section with its heading.
        public static string[] SplitToSections(string articleText)
        {
            return Regex.Split(articleText, @"(?m)^(?==+[^=\n].*?=+[ \t]*\r?$)");
        }
    }

    public static class Namespace
    {
        static readonly string[] Subjects = { "", "User|Gebruiker", "Wikipedia|Project", "File|Image|Bestand|Afbeelding", "MediaWiki", "Template|Sjabloon", "Help", "Category|Categorie" };

        /// The number of the namespace of a title, as far as it is one of the namespaces that every wiki has.
        public static int Determine(string title)
        {
            Match m = Regex.Match(title, @"^\s*:?\s*([^:]+?)[\s_]*:");
            if (!m.Success) return 0;
            string name = m.Groups[1].Value.Replace('_', ' ').ToLowerInvariant();
            bool talk = Regex.IsMatch(name, @"(^| )talk$|^overleg( |$)");
            string rest = Regex.Replace(name, @"(^| )talk$|^overleg( |$)", "").Trim();
            for (int i = 0; i < Subjects.Length; i++)
                if (Subjects[i].ToLowerInvariant().Split('|').Contains(rest)) return i * 2 + (talk ? 1 : 0);
            return 0;
        }
        public static bool IsMainSpace(string title) { return IsMainSpace(Determine(title)); }
        public static bool IsMainSpace(int key) { return key == 0; }
        public static bool IsTalk(string title) { return IsTalk(Determine(title)); }
        public static bool IsTalk(int key) { return key > 0 && key % 2 == 1; }
        public static bool IsUserSpace(string title) { int k = Determine(title); return k == 2 || k == 3; }
    }
}
namespace WikiFunctions.Parse
{
    public static class Parsers
    {
        /// The first call of this template in the text, or nothing.
        public static string GetTemplate(string articleText, string templateName)
        {
            System.Text.RegularExpressions.Regex r = Tools.NestedTemplateRegex(templateName);
            return r == null ? "" : r.Match(articleText).Value;
        }
    }
}
